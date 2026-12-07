//! The text strings of JSON lines: string values (not keys) of at least a minimum length, as
//! the bytes between their quotes, escapes kept.

/// Appends every string value of `json` with at least `min` bytes to `out`, each followed by a
/// newline, and returns how many there were. Keys (a string followed by `:`) are skipped; the
/// scan needs no valid JSON.
pub fn extract(json: &[u8], min: usize, out: &mut Vec<u8>) -> usize {
    let mut count = 0_usize;
    let mut start = None;
    let mut escaped = false;
    for (i, &byte) in json.iter().enumerate() {
        match (start, byte) {
            (Some(_), _) if escaped => escaped = false,
            (Some(_), b'\\') => escaped = true,
            (Some(from), b'"') => {
                start = None;
                let value = json.get(from..i).unwrap_or_default();
                let next = json
                    .iter()
                    .skip(i.saturating_add(1))
                    .find(|b| !b.is_ascii_whitespace());
                if value.len() >= min && next != Some(&b':') {
                    out.extend_from_slice(value);
                    out.push(b'\n');
                    count = count.wrapping_add(1);
                }
            }
            (None, b'"') => start = Some(i.saturating_add(1)),
            _ => {}
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_long_values_and_skips_keys_and_short_values() {
        let json = br#"{"a long key": "a long value", "k" : "x", "t":"esc \" aped"}"#;
        let mut out = Vec::new();
        assert_eq!(extract(json, 5, &mut out), 2);
        assert_eq!(out, b"a long value\nesc \\\" aped\n");
    }
}
