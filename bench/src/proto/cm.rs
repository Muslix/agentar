//! The core of prototype B (ADR 0031): a stream coded bit by bit, each bit predicted by a
//! context model ([`model`]) and coded with that chance by a binary arithmetic coder
//! ([`coder`]), the principle of context mixing. Own code after published descriptions of the
//! method, no code of paq, lpaq or cmix. Only integer arithmetic, so the coded bytes are the
//! same on every machine. Pure: gets bytes, knows no files.
//!
//! The coded bytes do not state their length: the frame around them does, and the model sizes
//! its tables by it, so unpacking needs the same length as packing had.

mod coder;
mod model;

use coder::{Decoder, Encoder};
use model::Model;

/// `bytes` coded with the context model, the highest bit of each byte first.
pub fn compress(bytes: &[u8]) -> Vec<u8> {
    let mut model = Model::new(bytes.len());
    let mut encoder = Encoder::default();
    for &byte in bytes {
        for shift in (0..8).rev() {
            let bit = byte.wrapping_shr(shift) & 1 == 1;
            encoder.code(bit, model.predict());
            model.update(bit);
        }
    }
    encoder.finish()
}

/// The `len` bytes that [`compress`] coded into `packed`. Bytes that [`compress`] did not
/// write give some `len` bytes; reading past the end of `packed` reads `0xff`.
pub fn decompress(packed: &[u8], len: usize) -> Vec<u8> {
    let mut model = Model::new(len);
    let mut decoder = Decoder::new(packed);
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        let mut byte = 0_u8;
        for _ in 0..8 {
            let bit = decoder.decode(model.predict());
            model.update(bit);
            byte = byte.wrapping_shl(1) | u8::from(bit);
        }
        out.push(byte);
    }
    out
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// `bytes` coded and decoded again.
    fn round_trip(bytes: &[u8]) -> Vec<u8> {
        let packed = compress(bytes);
        assert_eq!(decompress(&packed, bytes.len()), bytes);
        packed
    }

    /// The coded bytes are a format: these are the bytes of one short line, the same on every
    /// machine.
    #[test]
    fn the_coded_bytes_stay_the_same() {
        let line = br#"{"type":"assistant","text":"ok"}"#;
        let packed = round_trip(line);
        let hex: Vec<String> = packed.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(
            hex.concat(),
            "84dd8b868f9ae7ca409b87592b3a184eadcdfbba3ab4e8b0650f09d5e9b88b"
        );
    }

    #[test]
    fn nothing_and_one_byte_come_back() {
        assert_eq!(round_trip(b""), [0]);
        for byte in [0_u8, 1, 0x7f, 0x80, 0xff] {
            round_trip(&[byte]);
        }
    }

    #[test]
    fn every_fixture_comes_back_smaller() {
        for fixture in [
            include_bytes!("../../fixtures/agent-a/session-1.jsonl").as_slice(),
            include_bytes!("../../fixtures/agent-b/trace-1.jsonl"),
            include_bytes!("../../fixtures/agent-c/edge-cases.jsonl"),
            include_bytes!("../../fixtures/agent-c/timestamps-and-uuids.jsonl"),
        ] {
            assert!(round_trip(fixture).len() < fixture.len());
        }
    }

    #[test]
    fn repeated_text_costs_little() {
        let text = b"{\"role\":\"tool\",\"ok\":true}\n".repeat(400);
        assert!(round_trip(&text).len() < 200);
    }

    #[test]
    fn other_bytes_give_some_bytes_of_that_length() {
        assert_eq!(decompress(b"", 3).len(), 3);
        assert_eq!(decompress(&[0x55; 9], 5).len(), 5);
    }

    proptest! {
        #[test]
        fn every_stream_comes_back(bytes in prop::collection::vec(any::<u8>(), 0..2000)) {
            round_trip(&bytes);
        }

        #[test]
        fn every_stream_of_few_symbols_comes_back(
            bytes in prop::collection::vec(prop::sample::select(b"{}\":,ab\n".to_vec()), 0..4000)
        ) {
            round_trip(&bytes);
        }
    }
}
