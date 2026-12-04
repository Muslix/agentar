//! Base64 in long strings as binary: a string value whose text, alone or after a
//! `data:<media type>;base64,` prefix, is base64 of the standard alphabet with padding, holds
//! an uppercase letter, a lowercase letter and a digit (as in `bench analyze`, so hex digests
//! and long words do not count), and encodes back to exactly that text. Only unpacked and
//! counted: an image stays the bytes it is. Pure: knows no files.

use std::sync::LazyLock;

/// Base64 needs at least this many characters, as in `bench analyze`.
const MIN_CHARS: usize = 64;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Marks a byte that is not in [`ALPHABET`].
const NONE: u8 = 0xff;

/// The six bits of every byte of [`ALPHABET`], [`NONE`] for every other byte.
static SEXTETS: LazyLock<[u8; 256]> = LazyLock::new(|| {
    std::array::from_fn(|byte| {
        ALPHABET
            .iter()
            .position(|&letter| usize::from(letter) == byte)
            .and_then(|sextet| u8::try_from(sextet).ok())
            .unwrap_or(NONE)
    })
});

/// The base64 in a string value as written, with its quotes: the length of the part before it
/// (the opening quote and a `data:` prefix) and the bytes it decodes to. `None` when the value
/// holds no base64 that encodes back to the same text.
pub fn split(value: &[u8]) -> Option<(usize, Vec<u8>)> {
    let inner = value.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    let text = data_payload(inner).unwrap_or(inner);
    let mixed = text.iter().any(u8::is_ascii_uppercase)
        && text.iter().any(u8::is_ascii_lowercase)
        && text.iter().any(u8::is_ascii_digit);
    if text.len() < MIN_CHARS || !mixed {
        return None;
    }
    let binary = decode(text)?;
    let before = value.len().saturating_sub(text.len()).saturating_sub(1);
    (encode(&binary) == text).then_some((before, binary))
}

/// The string value as written: `prefix`, the base64 of `binary` and the closing quote.
pub fn join(prefix: &[u8], binary: &[u8]) -> Vec<u8> {
    let mut value = prefix.to_vec();
    value.extend_from_slice(&encode(binary));
    value.push(b'"');
    value
}

/// The part after `data:<media type>;base64,`, `None` without such a prefix.
fn data_payload(inner: &[u8]) -> Option<&[u8]> {
    let rest = inner.strip_prefix(b"data:")?;
    let comma = rest.iter().position(|&byte| byte == b',')?;
    let (head, payload) = rest.split_at_checked(comma)?;
    head.ends_with(b";base64").then(|| payload.get(1..))?
}

/// Standard base64 with padding to whole groups of four.
fn encode(binary: &[u8]) -> Vec<u8> {
    let mut text = Vec::with_capacity(
        binary
            .len()
            .saturating_mul(4)
            .div_euclid(3)
            .saturating_add(4),
    );
    for chunk in binary.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|index| chunk.get(index).copied().unwrap_or(0));
        let bits = u32::from_be_bytes([0, a, b, c]);
        for (index, shift) in [18_u32, 12, 6, 0].into_iter().enumerate() {
            let sextet = bits.checked_shr(shift).unwrap_or(0) & 0x3f;
            let letter = usize::try_from(sextet).ok().and_then(|at| ALPHABET.get(at));
            text.push(match letter {
                Some(&letter) if index <= chunk.len() => letter,
                _ => b'=',
            });
        }
    }
    text
}

/// The bytes of base64 in groups of four, `None` for a byte outside the alphabet or a group
/// that is all padding. Where the padding sits and the bits left over in the last group are not
/// checked here: [`split`] encodes back and compares.
fn decode(text: &[u8]) -> Option<Vec<u8>> {
    let mut binary = Vec::with_capacity(text.len());
    let mut groups = text.chunks_exact(4);
    for group in &mut groups {
        let mut bits = 0_u32;
        let mut chars = 0_u32;
        for &byte in group.iter().filter(|&&byte| byte != b'=') {
            let sextet = *SEXTETS.get(usize::from(byte))?;
            (sextet != NONE).then_some(())?;
            bits = bits.checked_shl(6)? | u32::from(sextet);
            chars = chars.saturating_add(1);
        }
        let bits = bits.checked_shl(6_u32.saturating_mul(4_u32.saturating_sub(chars)))?;
        let end = usize::try_from(chars).ok()?;
        binary.extend_from_slice(bits.to_be_bytes().get(1..end)?);
    }
    groups.remainder().is_empty().then_some(binary)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// A string value as written: `prefix`, then `text`, in quotes.
    fn value(prefix: &str, text: &str) -> Vec<u8> {
        format!("\"{prefix}{text}\"").into_bytes()
    }

    #[test]
    fn base64_alone_or_after_a_data_prefix_becomes_binary() {
        let binary: Vec<u8> = (0_u8..=255).collect();
        let text = String::from_utf8(encode(&binary)).unwrap();
        assert!(text.ends_with("+/w=="), "{text}");
        for prefix in ["", "data:image/png;base64,"] {
            let written = value(prefix, &text);
            let (before, decoded) = split(&written).unwrap();
            assert_eq!(before, prefix.len().saturating_add(1));
            assert_eq!(decoded, binary);
            assert_eq!(join(&written[..before], &decoded), written);
        }
        assert_eq!(encode(b"ab"), b"YWI=");
        assert_eq!(decode(b"YWI="), Some(b"ab".to_vec()));
    }

    #[test]
    fn other_strings_stay_text() {
        let long = "aGk1".repeat(16);
        assert!(split(&value("", &long)).is_some());
        let refused = [
            value("", &"aGk1".repeat(15)),
            value("", &"QUJD".repeat(16)),
            value("", &"0123456789abcdef".repeat(4)),
            value("", &format!("{long}Q")),
            value("", &format!("{long}Q===")),
            value("", &format!("{long}QUI_")),
            value("", &format!("{long}QUJ=")),
            value("", &format!("{long}====")),
            value("", &format!("QU=1{long}")),
            value("data:text/plain,", &long),
            value("data:image/png;base64", &long),
            long.clone().into_bytes(),
            format!("\"{long}").into_bytes(),
        ];
        for written in refused {
            let text = String::from_utf8_lossy(&written).into_owned();
            assert_eq!(split(&written), None, "{text}");
        }
    }

    proptest! {
        #[test]
        fn binary_comes_back_through_base64(
            binary in proptest::collection::vec(any::<u8>(), 0..200),
        ) {
            let text = String::from_utf8(encode(&binary)).unwrap();
            prop_assert_eq!(decode(text.as_bytes()), Some(binary.clone()));
            let written = value("data:application/octet-stream;base64,", &text);
            let back = split(&written).map(|(before, decoded)| join(&written[..before], &decoded));
            prop_assert!(back.is_none() || back == Some(written));
        }
    }
}
