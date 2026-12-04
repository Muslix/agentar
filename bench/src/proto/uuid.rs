//! UUIDs in their text form of 36 characters, `8-4-4-4-12` hex digits, as 16 bytes and back.
//! Pure: knows no files.
//!
//! Only this form is read: no braces, no `urn:uuid:` prefix, no form without hyphens. Hex
//! letters are written either all in lower or all in upper case; a UUID that mixes both does
//! not come back as written and stays text (the caller checks the way back).

/// The places of the hyphens in the 36 characters.
const HYPHENS: [usize; 4] = [8, 13, 18, 23];

/// The 16 bytes of a string value that is a UUID, as written with its quotes, and whether its
/// hex letters are upper case. `None` when the value is not a string of 36 characters, each a
/// hex digit or a hyphen where the form has one.
pub fn read(value: &[u8]) -> Option<([u8; 16], bool)> {
    let text = value.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    let digits: Vec<u8> = text.iter().copied().filter(|&byte| byte != b'-').collect();
    let form = text.len() == 36
        && HYPHENS.iter().all(|&at| text.get(at) == Some(&b'-'))
        && digits.len() == 32
        && digits.iter().all(u8::is_ascii_hexdigit);
    if !form {
        return None;
    }
    let mut bytes = [0; 16];
    for (byte, pair) in bytes.iter_mut().zip(digits.chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some((bytes, text.iter().any(u8::is_ascii_uppercase)))
}

/// The string value of a UUID as [`read`] takes it: with its quotes, hex letters in upper or
/// lower case.
pub fn write(bytes: &[u8; 16], upper: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(38);
    out.push(b'"');
    for (at, byte) in bytes.iter().enumerate() {
        if matches!(at, 4 | 6 | 8 | 10) {
            out.push(b'-');
        }
        let hex = if upper {
            format!("{byte:02X}")
        } else {
            format!("{byte:02x}")
        };
        out.extend_from_slice(hex.as_bytes());
    }
    out.push(b'"');
    out
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const BYTES: [u8; 16] = [
        0x5f, 0x0c, 0x2a, 0x8e, 0x1b, 0x7d, 0x4c, 0x39, 0x9e, 0x21, 0x0a, 0x6b, 0x3d, 0x4f, 0x8c,
        0x10,
    ];

    #[test]
    fn both_cases_come_back_as_written() {
        let lower = b"\"5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10\"";
        let upper = b"\"5F0C2A8E-1B7D-4C39-9E21-0A6B3D4F8C10\"";
        assert_eq!(read(lower), Some((BYTES, false)));
        assert_eq!(read(upper), Some((BYTES, true)));
        assert_eq!(write(&BYTES, false), lower);
        assert_eq!(write(&BYTES, true), upper);
        // Only digits: no letter to tell the case, lower case gives it back.
        let nil = b"\"00000000-0000-0000-0000-000000000000\"";
        assert_eq!(read(nil), Some(([0; 16], false)));
        assert_eq!(write(&[0; 16], false), nil);
    }

    #[test]
    fn mixed_case_reads_but_does_not_come_back() {
        let mixed = b"\"5f0c2a8e-1B7D-4c39-9e21-0a6b3d4f8c10\"";
        let (bytes, upper) = read(mixed).unwrap();
        assert_eq!(bytes, BYTES);
        assert_ne!(write(&bytes, upper), mixed);
    }

    #[test]
    fn other_forms_are_not_read() {
        for value in [
            &b"5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10"[..],
            b"\"{5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10}\"",
            b"\"urn:uuid:5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10\"",
            b"\"5f0c2a8e1b7d4c399e210a6b3d4f8c10\"",
            b"\"5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c1\"",
            b"\"5f0c2a8e_1b7d-4c39-9e21-0a6b3d4f8c10\"",
            b"\"5f0c2a8g-1b7d-4c39-9e21-0a6b3d4f8c10\"",
            b"\"5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c-0\"",
            b"\"+f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10\"",
            b"\"5f0c2a8\xc3\xa9-1b7d-4c39-9e21-0a6b3d4f8c1\"",
            b"\"",
        ] {
            assert_eq!(read(value), None, "{}", String::from_utf8_lossy(value));
        }
    }

    proptest! {
        #[test]
        fn any_uuid_comes_back_in_its_case(bytes in any::<[u8; 16]>(), upper in any::<bool>()) {
            let text = write(&bytes, upper);
            let letters = text.iter().any(u8::is_ascii_alphabetic);
            prop_assert_eq!(read(&text), Some((bytes, upper && letters)));
            prop_assert_eq!(write(&bytes, upper && letters), text);
        }
    }
}
