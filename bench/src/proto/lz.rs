//! The LZ methods next to zstd that prototype A chooses from for each stream (ADR 0030): LZMA2,
//! the method of `xz`, and brotli. Both are pure Rust, so the packed bytes are the same on every
//! machine. Pure: gets bytes, knows no files.
//!
//! Neither frame states its parameters: they follow from the length before compression, which
//! the frame of the prototype states. Unpacking reads at most one byte more than that length,
//! so a broken frame cannot make it hold more.

use std::io::{self, Read};

use lzma_rust2::{Lzma2Options, Lzma2Reader, Lzma2Writer};

/// The largest LZMA2 dictionary: 64 MiB, as `xz -9e`.
const LZMA2_DICT_MAX: usize = 1 << 26;
/// The smallest LZMA2 dictionary, as `xz`.
const LZMA2_DICT_MIN: usize = 1 << 12;
/// The longest match LZMA2 looks for and how deep it searches, as `xz -9e`.
const LZMA2_NICE_LEN: u32 = 273;
const LZMA2_DEPTH: i32 = 512;
/// The brotli quality, as `brotli -q 11`.
const BROTLI_QUALITY: i32 = 11;
/// The smallest and the largest brotli window (log 2): the largest is the large window of
/// `brotli --large_window=30`; above 24 the stream is a large-window stream.
const BROTLI_WINDOW_MIN: u32 = 10;
const BROTLI_WINDOW_MAX: u32 = 30;
const BROTLI_WINDOW_STANDARD: u32 = 24;

/// The LZMA2 dictionary for `len` bytes: the smallest power of two that holds them, between
/// [`LZMA2_DICT_MIN`] and [`LZMA2_DICT_MAX`].
fn lzma2_dict(len: usize) -> u32 {
    let dict = len
        .checked_next_power_of_two()
        .unwrap_or(LZMA2_DICT_MAX)
        .clamp(LZMA2_DICT_MIN, LZMA2_DICT_MAX);
    u32::try_from(dict).unwrap_or(u32::MAX)
}

/// `bytes` as one LZMA2 stream: preset 9 with the match search of `xz -9e`, the dictionary as
/// [`lzma2_dict`] says.
pub fn lzma2(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut options = Lzma2Options::with_preset(9);
    options.lzma_options.dict_size = lzma2_dict(bytes.len());
    options.lzma_options.nice_len = LZMA2_NICE_LEN;
    options.lzma_options.depth_limit = LZMA2_DEPTH;
    let mut writer = Lzma2Writer::new(Vec::new(), options);
    io::Write::write_all(&mut writer, bytes)?;
    writer.finish()
}

/// The `len` bytes that [`lzma2`] packed into `packed`, `None` when they are not that many.
pub fn unlzma2(packed: &[u8], len: usize) -> io::Result<Option<Vec<u8>>> {
    read_exactly(Lzma2Reader::new(packed, lzma2_dict(len), None), len)
}

/// The brotli window (log 2) for `len` bytes: the smallest that holds them, between
/// [`BROTLI_WINDOW_MIN`] and [`BROTLI_WINDOW_MAX`].
fn brotli_window(len: usize) -> u32 {
    len.checked_next_power_of_two()
        .map_or(BROTLI_WINDOW_MAX, usize::trailing_zeros)
        .clamp(BROTLI_WINDOW_MIN, BROTLI_WINDOW_MAX)
}

/// `bytes` as one brotli stream at quality 11, the window as [`brotli_window`] says.
pub fn brotli(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let window = brotli_window(bytes.len());
    let params = brotli::enc::BrotliEncoderParams {
        quality: BROTLI_QUALITY,
        lgwin: i32::try_from(window).unwrap_or_default(),
        large_window: window > BROTLI_WINDOW_STANDARD,
        size_hint: bytes.len(),
        ..Default::default()
    };
    let mut out = Vec::new();
    brotli::BrotliCompress(&mut &bytes[..], &mut out, &params)?;
    Ok(out)
}

/// The `len` bytes that [`brotli`] packed into `packed`, `None` when they are not that many.
pub fn unbrotli(packed: &[u8], len: usize) -> io::Result<Option<Vec<u8>>> {
    read_exactly(brotli::Decompressor::new(packed, 4096), len)
}

/// The bytes `reader` gives, `None` when they are not `len`; reads no more than one byte past
/// `len` and reserves only `len`.
fn read_exactly(reader: impl Read, len: usize) -> io::Result<Option<Vec<u8>>> {
    let mut out = Vec::new();
    out.try_reserve_exact(len).map_err(io::Error::other)?;
    let limit = u64::try_from(len).unwrap_or(u64::MAX).saturating_add(1);
    reader.take(limit).read_to_end(&mut out)?;
    Ok((out.len() == len).then_some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Invented text that repeats with small changes.
    fn text(lines: usize) -> Vec<u8> {
        (0..lines)
            .map(|line| format!("test case_{} ... ok, took {} ms\n", line % 17, line % 5))
            .collect::<Vec<String>>()
            .concat()
            .into_bytes()
    }

    #[test]
    fn both_methods_give_the_bytes_back_and_pack_repeats_small() {
        for input in [Vec::new(), b"x".to_vec(), text(2000)] {
            for (pack, unpack) in [
                (
                    lzma2 as fn(&[u8]) -> io::Result<Vec<u8>>,
                    unlzma2 as fn(&[u8], usize) -> _,
                ),
                (brotli, unbrotli),
            ] {
                let packed = pack(&input).unwrap();
                assert_eq!(unpack(&packed, input.len()).unwrap(), Some(input.clone()));
                // A length other than the packed one is refused, also a longer one.
                let wrong = input.len().saturating_add(1);
                assert_eq!(unpack(&packed, wrong).unwrap(), None);
                if let Some(shorter) = input.len().checked_sub(1) {
                    assert_eq!(unpack(&packed, shorter).unwrap(), None);
                }
                if input.len() > 1000 {
                    assert!(
                        packed.len() < input.len().div_euclid(20),
                        "{}",
                        packed.len()
                    );
                }
            }
        }
    }

    #[test]
    fn broken_streams_and_huge_lengths_are_refused() {
        let packed = brotli(&text(100)).unwrap();
        assert!(unbrotli(&packed[..packed.len().div_euclid(2)], 3100).is_err());
        assert!(unlzma2(b"\xff\xff\xff", 10).is_err());
        assert!(unbrotli(&packed, usize::MAX).is_err());
    }

    #[test]
    fn parameters_follow_the_length() {
        assert_eq!(lzma2_dict(0), 1 << 12);
        assert_eq!(lzma2_dict(5000), 1 << 13);
        assert_eq!(lzma2_dict(usize::MAX), 1 << 26);
        assert_eq!(brotli_window(0), 10);
        assert_eq!(brotli_window(1 << 20), 20);
        assert_eq!(brotli_window((1_usize << 25).saturating_add(1)), 26);
        assert_eq!(brotli_window(usize::MAX), 30);
    }
}
