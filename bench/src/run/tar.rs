//! Tar archives as `bench run` writes them: POSIX ustar, regular files only, with fixed
//! metadata (mode 0644, owner and group 0, time 0, no user or group names), so the same files
//! in the same order always give the same bytes: pure.

/// Size of a tar block: every header, and every file padded with zero bytes.
pub const BLOCK: usize = 512;

/// The largest file a ustar header can describe: eleven octal digits.
const MAX_SIZE: u64 = 0o77_777_777_777;

/// The header block of a file. A path longer than 100 bytes is split at a `/` into a prefix of
/// at most 155 bytes and a name of at most 100.
pub fn header(path: &str, size: u64) -> Result<Vec<u8>, String> {
    let (prefix, name) = split_path(path)
        .ok_or_else(|| format!("a path of {} bytes does not fit a tar header", path.len()))?;
    if size > MAX_SIZE {
        return Err(format!("a file of {size} bytes does not fit a tar header"));
    }
    let size = format!("{size:011o}");
    let unsummed = layout(prefix, name, &size, b"        ");
    let sum: u32 = unsummed.iter().map(|&byte| u32::from(byte)).sum();
    Ok(layout(
        prefix,
        name,
        &size,
        format!("{sum:06o}\0 ").as_bytes(),
    ))
}

/// The header with every field in place, the checksum field as given.
fn layout(prefix: &str, name: &str, size: &str, checksum: &[u8]) -> Vec<u8> {
    let fields: [(&[u8], usize); 17] = [
        (name.as_bytes(), 100),
        (b"0000644", 8),
        (b"0000000", 8),
        (b"0000000", 8),
        (size.as_bytes(), 12),
        (b"00000000000", 12),
        (checksum, 8),
        (b"0", 1),
        (b"", 100),
        (b"ustar\0", 6),
        (b"00", 2),
        (b"", 32),
        (b"", 32),
        (b"", 8),
        (b"", 8),
        (prefix.as_bytes(), 155),
        (b"", 12),
    ];
    fields
        .iter()
        .flat_map(|&(value, width)| {
            value
                .iter()
                .copied()
                .chain(std::iter::repeat(0))
                .take(width)
        })
        .collect()
}

/// Prefix and name of a path, `None` when it cannot be split to fit.
fn split_path(path: &str) -> Option<(&str, &str)> {
    if path.len() <= 100 {
        return Some(("", path));
    }
    path.match_indices('/')
        .filter_map(|(at, _)| path.split_at_checked(at))
        .map(|(prefix, rest)| (prefix, rest.strip_prefix('/').unwrap_or(rest)))
        .find(|(prefix, name)| prefix.len() <= 155 && !name.is_empty() && name.len() <= 100)
}

/// The zero bytes after a file of `size` bytes, up to the next block.
pub fn padding(size: u64) -> u64 {
    size.checked_next_multiple_of(512)
        .and_then(|end| end.checked_sub(size))
        .unwrap_or_default()
}

/// Path and size from a header block; `None` for a block of zero bytes, which ends the archive.
pub fn parse(block: &[u8]) -> Result<Option<(String, u64)>, String> {
    if block.iter().all(|&byte| byte == 0) {
        return Ok(None);
    }
    let field = |from: usize, to: usize| {
        let bytes = block.get(from..to).unwrap_or_default();
        let end = bytes
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(bytes.len());
        String::from_utf8_lossy(bytes.get(..end).unwrap_or_default()).into_owned()
    };
    if field(257, 263) != "ustar" {
        return Err("not a ustar header".to_owned());
    }
    let size = field(124, 136);
    let size = u64::from_str_radix(size.trim(), 8)
        .map_err(|_| format!("size '{}' is not octal", size.escape_default()))?;
    let (prefix, name) = (field(345, 500), field(0, 100));
    let path = if prefix.is_empty() {
        name
    } else {
        format!("{prefix}/{name}")
    };
    Ok(Some((path, size)))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn a_header_has_fixed_fields_and_a_checksum() {
        let block = header("agent-a/session-1.jsonl", 3347).expect("fits");
        assert_eq!(block.len(), BLOCK);
        assert_eq!(&block[..23], b"agent-a/session-1.jsonl");
        assert_eq!(&block[100..108], b"0000644\0");
        assert_eq!(&block[124..136], b"00000006423\0");
        assert_eq!(&block[136..148], b"00000000000\0");
        assert_eq!(block[156], b'0');
        assert_eq!(&block[257..265], b"ustar\x0000");
        let unsummed: u32 = block
            .iter()
            .enumerate()
            .map(|(at, &byte)| {
                if (148..156).contains(&at) {
                    32
                } else {
                    u32::from(byte)
                }
            })
            .sum();
        assert_eq!(&block[148..156], format!("{unsummed:06o}\0 ").as_bytes());
    }

    #[test]
    fn long_paths_are_split_or_refused() {
        let long = format!("{}/{}", "d".repeat(150), "f".repeat(100));
        let block = header(&long, 1).expect("fits");
        assert_eq!(parse(&block), Ok(Some((long, 1))));
        let refused = "f".repeat(101);
        assert_eq!(
            header(&refused, 1),
            Err("a path of 101 bytes does not fit a tar header".to_owned())
        );
        let name_too_long = format!("d/{}", "f".repeat(101));
        assert!(header(&name_too_long, 1).is_err());
        assert!(header(&format!("{}/", "d".repeat(101)), 1).is_err());
    }

    #[test]
    fn sizes_above_eight_gib_are_refused() {
        assert!(header("a", MAX_SIZE).is_ok());
        assert_eq!(
            header("a", 0o100_000_000_000),
            Err("a file of 8589934592 bytes does not fit a tar header".to_owned())
        );
    }

    #[test]
    fn padding_fills_the_block() {
        assert_eq!(padding(0), 0);
        assert_eq!(padding(1), 511);
        assert_eq!(padding(512), 0);
        assert_eq!(padding(513), 511);
        assert_eq!(padding(u64::MAX), 0);
    }

    #[test]
    fn broken_headers_are_errors() {
        assert_eq!(parse(&[0; BLOCK]), Ok(None));
        let mut block = header("a", 1).expect("fits");
        block[124] = b'9';
        assert_eq!(
            parse(&block),
            Err("size '90000000001' is not octal".to_owned())
        );
        assert_eq!(parse(&[1; BLOCK]), Err("not a ustar header".to_owned()));
    }

    proptest! {
        #[test]
        fn headers_read_back(path in "[a-z0-9._-]{1,40}(/[a-z0-9._-]{1,40}){0,3}", size in 0..=MAX_SIZE) {
            let block = header(&path, size).expect("fits");
            prop_assert_eq!(block.len(), BLOCK);
            prop_assert_eq!(parse(&block), Ok(Some((path, size))));
        }
    }
}
