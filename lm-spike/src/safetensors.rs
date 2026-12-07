//! Tensors of a safetensors file: an 8-byte little-endian header length, a JSON header with
//! dtype, shape and byte offsets of every tensor, then the data.

use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Deserialize)]
struct Entry {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [usize; 2],
}

pub struct Tensors {
    data: Vec<u8>,
    start: usize,
    header: Map<String, Value>,
}

impl Tensors {
    /// # Errors
    ///
    /// When the header is cut off or not JSON.
    pub fn parse(data: Vec<u8>) -> Result<Self, String> {
        let length: [u8; 8] = data
            .get(..8)
            .and_then(|b| b.try_into().ok())
            .unwrap_or_default();
        let start = usize::try_from(u64::from_le_bytes(length))
            .unwrap_or(usize::MAX)
            .saturating_add(8);
        let header = data
            .get(8..start)
            .ok_or("safetensors: the header is cut off")?;
        let header = serde_json::from_slice(header).map_err(|e| format!("safetensors: {e}"))?;
        Ok(Self {
            data,
            start,
            header,
        })
    }

    /// The bfloat16 values (their bits) of the tensor `name`, with its shape.
    ///
    /// # Errors
    ///
    /// When there is no such tensor or it is not bfloat16 of its shape.
    pub fn bf16(&self, name: &str) -> Result<(Vec<u16>, Vec<usize>), String> {
        let value = self.header.get(name).cloned().unwrap_or_default();
        let entry: Entry = serde_json::from_value(value).map_err(|e| format!("{name}: {e}"))?;
        let [from, to] = entry
            .data_offsets
            .map(|offset| offset.saturating_add(self.start));
        let bytes = self.data.get(from..to).unwrap_or_default();
        let count = entry.shape.iter().product::<usize>().saturating_mul(2);
        if entry.dtype != "BF16" || bytes.len() != count {
            return Err(format!("{name}: not {count} bytes of BF16"));
        }
        let values = bytes
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes(b.try_into().unwrap_or_default()));
        Ok((values.collect(), entry.shape))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn file(header: &str, data: &[u8]) -> Vec<u8> {
        let mut bytes = u64::try_from(header.len()).unwrap().to_le_bytes().to_vec();
        bytes.extend_from_slice(header.as_bytes());
        bytes.extend_from_slice(data);
        bytes
    }

    #[test]
    fn reads_bf16_tensors_and_names_what_is_wrong() {
        let header = r#"{"__metadata__":{"format":"pt"},"a":{"dtype":"BF16","shape":[2],"data_offsets":[0,4]},"b":{"dtype":"F32","shape":[1],"data_offsets":[0,4]},"c":{"dtype":"BF16","shape":[4],"data_offsets":[0,8]}}"#;
        let tensors = Tensors::parse(file(header, &[0x80, 0x3f, 0, 0xc0])).unwrap();
        assert_eq!(tensors.bf16("a").unwrap(), (vec![0x3f80, 0xc000], vec![2]));
        assert_eq!(tensors.bf16("b").unwrap_err(), "b: not 2 bytes of BF16");
        assert_eq!(tensors.bf16("c").unwrap_err(), "c: not 8 bytes of BF16");
        assert!(
            tensors
                .bf16("d")
                .unwrap_err()
                .starts_with("d: invalid type: null")
        );
        assert_eq!(
            Tensors::parse(vec![1, 2]).err().unwrap(),
            "safetensors: the header is cut off"
        );
        assert!(
            Tensors::parse(file("{", &[]))
                .err()
                .unwrap()
                .starts_with("safetensors: EOF")
        );
    }
}
