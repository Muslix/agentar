//! Lengths and slices in a stream of bytes: a length is an unsigned LEB128, seven bits to a
//! byte, lowest first. Pure.

/// Appends `len` as LEB128.
pub fn put_len(out: &mut Vec<u8>, len: usize) {
    let mut rest = u64::try_from(len).unwrap_or(u64::MAX);
    loop {
        let low = u8::try_from(rest & 0x7f).unwrap_or_default();
        rest = rest.checked_shr(7).unwrap_or(0);
        if rest == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// Takes a length that [`put_len`] wrote from the front of `input`. `None` when `input` ends
/// first or the number does not fit.
pub fn take_len(input: &mut &[u8]) -> Option<usize> {
    let mut len = 0_u64;
    for shift in (0_u32..64).step_by(7) {
        let (&byte, rest) = input.split_first()?;
        *input = rest;
        let bits = u64::from(byte & 0x7f);
        len |= bits
            .checked_shl(shift)
            .filter(|&part| part.checked_shr(shift) == Some(bits))?;
        if byte & 0x80 == 0 {
            return usize::try_from(len).ok();
        }
    }
    None
}

/// Takes `len` bytes from the front of `input`, `None` when it holds fewer.
pub fn take<'a>(input: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (taken, rest) = input.split_at_checked(len)?;
    *input = rest;
    Some(taken)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn lengths_take_one_byte_per_seven_bits() {
        let mut out = Vec::new();
        for len in [0, 127, 128, 300] {
            put_len(&mut out, len);
        }
        assert_eq!(out, [0x00, 0x7f, 0x80, 0x01, 0xac, 0x02]);
        let mut input = out.as_slice();
        let back: Vec<Option<usize>> = (0..5).map(|_| take_len(&mut input)).collect();
        assert_eq!(back, [Some(0), Some(127), Some(128), Some(300), None]);
    }

    #[test]
    fn broken_lengths_and_short_input_are_refused() {
        assert_eq!(take_len(&mut &[0x80][..]), None);
        assert_eq!(take_len(&mut &[0xff; 10][..]), None);
        let mut too_big = vec![0xff; 9];
        too_big.push(0x7f);
        assert_eq!(take_len(&mut too_big.as_slice()), None);
        let mut too_long = vec![0xff; 9];
        too_long.push(0x81);
        assert_eq!(take_len(&mut too_long.as_slice()), None);
        let mut input = &b"abc"[..];
        assert_eq!(take(&mut input, 2), Some(&b"ab"[..]));
        assert_eq!(take(&mut input, 2), None);
        assert_eq!(input, b"c");
    }

    proptest! {
        #[test]
        fn every_length_comes_back(lens in proptest::collection::vec(any::<usize>(), 0..20)) {
            let mut out = Vec::new();
            for &len in &lens {
                put_len(&mut out, len);
            }
            let mut input = out.as_slice();
            for &len in &lens {
                prop_assert_eq!(take_len(&mut input), Some(len));
            }
            prop_assert!(input.is_empty());
        }
    }
}
