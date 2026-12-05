//! A byte-level BPE tokenizer from `vocab.json` and `merges.txt` (the GPT-2 scheme).
//!
//! Any split of the bytes into tokens decodes back exactly, so the split only has to come
//! close to the one the model was trained with: digits one by one, then words, runs of other
//! signs and runs of white space roughly as the GPT-2 pattern splits them. A byte without a
//! token of its own (`SmolLM2` has none for 21 bytes that UTF-8 text never or hardly ever holds)
//! becomes token 0 and is counted by [`Tokenizer::unknown`]; a coder would add it as an escape.

use std::collections::HashMap;

pub struct Tokenizer {
    bytes: Vec<Vec<u8>>,
    singles: [Option<u32>; 256],
    merges: HashMap<(u32, u32), (usize, u32)>,
}

/// The characters GPT-2 writes for the bytes 0 to 255 in its vocabulary.
fn byte_chars() -> HashMap<char, u8> {
    let mut extra = 256_u32;
    (0..=255_u8)
        .map(|byte| {
            let printable = matches!(byte, b'!'..=b'~' | 0xa1..=0xac | 0xae..=0xff);
            let code = if printable {
                u32::from(byte)
            } else {
                extra = extra.wrapping_add(1);
                extra.wrapping_sub(1)
            };
            (char::from_u32(code).unwrap_or_default(), byte)
        })
        .collect()
}

impl Tokenizer {
    /// # Errors
    ///
    /// When `vocab` is not a JSON object of tokens and numbers.
    pub fn new(vocab: &str, merges: &str) -> Result<Self, String> {
        let vocab: HashMap<String, u32> =
            serde_json::from_str(vocab).map_err(|e| format!("vocab.json: {e}"))?;
        let chars = byte_chars();
        let size = vocab.values().max().map_or(0, |&id| id.wrapping_add(1));
        let mut sorted: Vec<(&String, &u32)> = vocab.iter().collect();
        sorted.sort_by_key(|&(_, &id)| id);
        let decode = |token: &str| -> Option<Vec<u8>> {
            token.chars().map(|c| chars.get(&c).copied()).collect()
        };
        let decoded: Vec<(u32, Vec<u8>)> = sorted
            .into_iter()
            .filter_map(|(token, &id)| Some((id, decode(token)?)))
            .collect();
        let mut ids = HashMap::new();
        for (id, token) in &decoded {
            ids.entry(token.clone()).or_insert(*id);
        }
        let by_id: HashMap<u32, Vec<u8>> = decoded.into_iter().collect();
        let bytes = (0..size)
            .map(|id| by_id.get(&id).cloned().unwrap_or_default())
            .collect();
        let mut singles = [None; 256];
        for (byte, single) in (0..=255_u8).zip(&mut singles) {
            *single = ids.get(&vec![byte]).copied();
        }
        let mut table = HashMap::new();
        for (rank, line) in merges
            .lines()
            .filter(|line| !line.starts_with("#version"))
            .enumerate()
        {
            let pair: Vec<Option<&u32>> = line.split(' ').map(|part| vocab.get(part)).collect();
            let joined = vocab.get(&line.replace(' ', ""));
            if let ([Some(left), Some(right)], Some(&joined)) = (pair.as_slice(), joined) {
                table.entry((**left, **right)).or_insert((rank, joined));
            }
        }
        Ok(Self {
            bytes,
            singles,
            merges: table,
        })
    }

    /// How many bytes of `text` have no token of their own.
    pub fn unknown(&self, text: &[u8]) -> usize {
        text.iter().filter(|&&b| self.single(b).is_none()).count()
    }

    fn single(&self, byte: u8) -> Option<u32> {
        self.singles.get(usize::from(byte)).copied().flatten()
    }

    pub fn vocab_size(&self) -> usize {
        self.bytes.len()
    }

    /// The bytes of `token`.
    pub fn bytes(&self, token: u32) -> &[u8] {
        self.bytes
            .get(usize::try_from(token).unwrap_or(usize::MAX))
            .map_or(&[], Vec::as_slice)
    }

    pub fn encode(&self, text: &[u8]) -> Vec<u32> {
        let mut cache: HashMap<&[u8], Vec<u32>> = HashMap::new();
        let mut tokens = Vec::new();
        for piece in pieces(text) {
            let ids = cache.entry(piece).or_insert_with(|| self.merge(piece));
            tokens.extend_from_slice(ids);
        }
        tokens
    }

    pub fn decode(&self, tokens: &[u32]) -> Vec<u8> {
        tokens
            .iter()
            .flat_map(|&token| self.bytes(token))
            .copied()
            .collect()
    }

    /// The tokens of one piece: its bytes, then the pair of lowest rank merged again and again.
    fn merge(&self, piece: &[u8]) -> Vec<u32> {
        let mut ids: Vec<u32> = piece.iter().map(|&b| self.single(b).unwrap_or(0)).collect();
        loop {
            let best = ids
                .windows(2)
                .enumerate()
                .filter_map(|(at, pair)| {
                    Some((self.merges.get(&(*pair.first()?, *pair.last()?))?, at))
                })
                .min();
            let Some((&(_, merged), at)) = best else {
                return ids;
            };
            ids.splice(at..at.saturating_add(2), [merged]);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Letter,
    Digit,
    Space,
    Other,
}

fn class(c: char) -> Class {
    if c.is_alphabetic() {
        Class::Letter
    } else if c.is_numeric() {
        Class::Digit
    } else if c.is_whitespace() {
        Class::Space
    } else {
        Class::Other
    }
}

/// The pieces BPE runs on, in order; together they are `text`. Bytes that are not UTF-8 are
/// pieces of their own.
pub fn pieces(text: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    for chunk in text.utf8_chunks() {
        let valid = chunk.valid();
        let mut rest = valid;
        while let Some(length) = piece(rest) {
            let (head, tail) = rest.split_at(length);
            out.push(head.as_bytes());
            rest = tail;
        }
        out.extend(chunk.invalid().iter().map(std::slice::from_ref));
    }
    out
}

/// The length in bytes of the first piece of `text`, none for an empty text.
fn piece(text: &str) -> Option<usize> {
    let mut chars = text
        .char_indices()
        .map(|(at, c)| (at, c, class(c)))
        .peekable();
    let (_, first, first_class) = chars.next()?;
    if first_class == Class::Digit {
        return Some(first.len_utf8());
    }
    if first == '\'' {
        let contraction = ["s", "t", "re", "ve", "m", "ll", "d"]
            .iter()
            .find(|c| text.get(1..).is_some_and(|rest| rest.starts_with(*c)));
        if let Some(c) = contraction {
            return Some(c.len().saturating_add(1));
        }
    }
    let run_class = match (first, chars.peek()) {
        (' ', Some(&(_, _, next))) if matches!(next, Class::Letter | Class::Other) => {
            chars.next();
            next
        }
        _ => first_class,
    };
    let mut last = None;
    while let Some(&(at, _, _)) = chars.peek().filter(|&&(_, _, next)| next == run_class) {
        last = Some(at);
        chars.next();
    }
    let rest = chars.peek().map_or(text.len(), |&(at, _, _)| at);
    match last {
        Some(at) if run_class == Class::Space && rest < text.len() => Some(at),
        _ => Some(rest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// A vocabulary with every byte and the merges "h"+"e", "he"+"y", " "+"hey".
    pub fn tokenizer() -> Tokenizer {
        let chars = byte_chars();
        let mut vocab: Vec<(String, u32)> = chars
            .iter()
            .map(|(&c, &b)| (c.to_string(), u32::from(b)))
            .collect();
        vocab.extend([
            ("he".into(), 256),
            ("hey".into(), 257),
            ("Ġhey".into(), 258),
            ("<|x|>".into(), 259),
            ("é".into(), 300),
        ]);
        let vocab = serde_json::to_string(&vocab.into_iter().collect::<HashMap<_, _>>()).unwrap();
        Tokenizer::new(&vocab, "#version: 0.2\nh e\nhe y\nĠ hey\nq q\n").unwrap()
    }

    #[test]
    fn splits_like_the_gpt2_pattern() {
        let text = "Hello  world's 2024!! \n\nx\u{3b1}\u{3b2} 've ok?";
        let split: Vec<&str> = pieces(text.as_bytes())
            .into_iter()
            .map(|p| std::str::from_utf8(p).unwrap())
            .collect();
        assert_eq!(
            split,
            [
                "Hello",
                " ",
                " world",
                "'s",
                " ",
                "2",
                "0",
                "2",
                "4",
                "!!",
                " \n",
                "\n",
                "x\u{3b1}\u{3b2}",
                " '",
                "ve",
                " ok",
                "?"
            ]
        );
        assert_eq!(pieces(b"a\xffb  "), [&b"a"[..], b"\xff", b"b", b"  "]);
    }

    #[test]
    fn merges_by_rank_and_decodes_back() {
        let tokenizer = tokenizer();
        assert_eq!(tokenizer.vocab_size(), 301);
        assert_eq!(tokenizer.encode(b"hey hey he"), [257, 258, 32, 256]);
        assert_eq!(tokenizer.bytes(256), b"he");
        assert_eq!(tokenizer.bytes(400), b"");
        assert!(
            Tokenizer::new("{", "")
                .err()
                .unwrap()
                .starts_with("vocab.json:")
        );
        let few = Tokenizer::new("{\"a\":1,\"b\":2}", "").unwrap();
        assert_eq!(
            (few.unknown(b"abc"), few.encode(b"abc")),
            (1, vec![1, 2, 0])
        );
    }

    proptest! {
        #[test]
        fn every_text_comes_back(text in proptest::collection::vec(any::<u8>(), 0..200)) {
            let tokenizer = tokenizer();
            prop_assert_eq!(tokenizer.decode(&tokenizer.encode(&text)), text);
        }
    }
}
