//! Prototype 1 as an archive that grows by appending (ADR 0043): one segment per file, each
//! packed on its own, and one store of long strings over all of them. A segment holds the
//! streams of its file and the long strings that come into the store with it; a reference to a
//! long string that an earlier segment brought names its entry by its number in the whole
//! store, so it points back, never forward. No zstd window spans segments, and no segment is
//! ever taken out. Pure: gets bytes, knows no files; `bench proto append`, `unpack-archive` and
//! `fetch` keep the segments in a directory.
//!
//! Fetching one file reads the heads of the segments up to its own to find it by its name
//! ([`named`]), its segment ([`Parts`]), and the store frames of only the earlier segments that
//! hold a long string it refers to ([`Parts::earlier`], [`load`]); [`missing`] says how far to
//! read a segment for that.
//!
//! A segment: [`MAGIC`], then frames as prototype 1 writes them ([`pack::put_zstd_frame`]):
//! the head, the two frames of the entries it adds to the store ([`Store::encode_from`]), and
//! one per stream of its file, in the order of the head. The head holds the name of the file,
//! the number of the first entry the segment adds, the BLAKE3 of the file, whether its last
//! line has no newline, and the names of its streams.

use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path};

use super::bytes::{put_len, take, take_len};
use super::pack;
use super::search::Text;
use super::store::Store;
use super::streams::Streams;
use super::timings::Timer;

/// The start of every segment, with its version.
const MAGIC: &[u8] = b"agentar-segment-1\n";

/// The bytes of a BLAKE3.
const HASH: usize = 32;

/// The fewest bytes before the bytes a frame keeps: its kind and two lengths of one byte each.
const FRAME_HEAD_MIN: usize = 3;

/// The most bytes before the bytes a frame keeps: its kind and two lengths of ten bytes each.
const FRAME_HEAD_MAX: usize = 21;

/// The frames at the start of a segment that hold its head.
pub const HEAD_FRAMES: usize = 1;

/// The frames at the start of a segment that hold its head and the entries it adds to the
/// store.
pub const STORE_FRAMES: usize = 3;

/// What the head of a segment says.
#[derive(Debug)]
struct Head {
    /// The name of the file: a relative path ([`relative`]).
    name: String,
    /// The number of the first entry the segment adds to the store.
    first: usize,
    /// The BLAKE3 of the file.
    checksum: [u8; HASH],
    /// Whether the last line of the file has no newline.
    unterminated: bool,
    /// The names of the streams of the file ([`Streams::parts`]).
    streams: Vec<Vec<u8>>,
}

/// `file`, named `name`, packed as the next segment of an archive whose earlier segments hold
/// the entries of `store`, its zstd frames at `level`; afterwards `store` holds the entries the
/// segment adds, too. Reads the segment again as [`read`] does, so it fails when the file does
/// not come back byte for byte; and when `name` is not a relative path ([`relative`]).
pub fn append(name: &str, file: &[u8], store: &mut Store, level: i32) -> io::Result<Vec<u8>> {
    if !relative(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a file to append needs a relative path without ..",
        ));
    }
    let first = store.len();
    let streams = Streams::split(file, store);
    let parts = streams.parts();
    let head = Head {
        name: name.to_owned(),
        first,
        checksum: *blake3::hash(file).as_bytes(),
        unterminated: !file.is_empty() && !file.ends_with(b"\n"),
        streams: parts.iter().map(|(stream, _)| stream.clone()).collect(),
    };
    let (text, binary) = store.encode_from(first);
    let mut zstd = pack::compressor(&[], level)?;
    let mut segment = MAGIC.to_vec();
    let fixed = [write_head(&head), text, binary];
    let frames = fixed.iter().map(Vec::as_slice);
    for bytes in frames.chain(parts.iter().map(|&(_, bytes)| bytes)) {
        pack::put_zstd_frame(&mut segment, bytes, &mut zstd)?;
    }
    store.truncate(first);
    read(&segment, store)?;
    Ok(segment)
}

/// The name and the bytes of the file of `segment`, the next segment of an archive whose
/// earlier segments hold the entries of `store`; afterwards `store` holds the entries the
/// segment adds, too. Fails when the segment is broken or follows other segments, and when the
/// file does not come back with the BLAKE3 its head names.
pub fn read(segment: &[u8], store: &mut Store) -> io::Result<(String, Vec<u8>)> {
    Parts::new(segment)?.rebuild(store)
}

/// The lines of the file of `segment` and how many of them hold `text` as
/// [`search`](super::search) counts it, without rebuilding them ([`Streams::search`]):
/// `found` tells for every entry of the earlier segments whether it holds `text`, and
/// afterwards for the entries `segment` adds too, each searched once, here. Fails when the
/// segment is broken or follows other segments than those of `found`.
pub fn search(segment: &[u8], text: &Text, found: &mut Vec<bool>) -> io::Result<(u64, u64)> {
    let parts = Parts::new(segment)?;
    (parts.head.first == found.len())
        .then_some(())
        .ok_or_else(broken)?;
    let [stored, binary] = &parts.store;
    let store = Store::decode(stored, binary, &mut Timer::off()).ok_or_else(broken)?;
    found.extend(store.entries().map(|entry| text.in_value(entry)));
    parts.streams.search(text, found).ok_or_else(broken)
}

/// A segment taken apart without the store of the archive: its head, the two frames of the
/// entries it adds to the store, and the streams of its file.
#[derive(Debug)]
pub struct Parts {
    head: Head,
    store: [Vec<u8>; 2],
    streams: Streams,
}

impl Parts {
    /// The parts of `segment`; fails when it is broken.
    pub fn new(segment: &[u8]) -> io::Result<Self> {
        let mut frames = Frames::new(segment)?;
        let head = read_head(&frames.next()?).ok_or_else(broken)?;
        let store = [frames.next()?, frames.next()?];
        let mut parts = Vec::with_capacity(head.streams.len());
        for name in &head.streams {
            parts.push((name.clone(), frames.next()?));
        }
        frames.rest.is_empty().then_some(()).ok_or_else(broken)?;
        let streams = Streams::from_parts(parts).ok_or_else(broken)?;
        Ok(Self {
            head,
            store,
            streams,
        })
    }

    /// The numbers of the earlier segments that hold a long string the file refers to, given
    /// `firsts`, the number of the first entry each earlier segment adds, in their order.
    pub fn earlier(&self, firsts: &[usize]) -> BTreeSet<usize> {
        let groups = self.streams.groups().into_iter().flatten();
        groups
            .filter(|&entry| entry < self.head.first)
            .map(|entry| {
                firsts
                    .partition_point(|&first| first <= entry)
                    .saturating_sub(1)
            })
            .collect()
    }

    /// The name and the bytes of the file, with `store` holding the entries of the earlier
    /// segments that [`Self::earlier`] names, each under its number, and none from the first
    /// entry of this segment on: the rest of the store is not needed, so not read. Fails as
    /// [`read`] does.
    pub fn fetch(self, mut store: Store) -> io::Result<(String, Vec<u8>)> {
        store.skip_to(self.head.first);
        self.rebuild(&mut store)
    }

    /// The name and the bytes of the file, as [`read`] gives them.
    fn rebuild(self, store: &mut Store) -> io::Result<(String, Vec<u8>)> {
        (self.head.first == store.len())
            .then_some(())
            .ok_or_else(broken)?;
        let [text, binary] = &self.store;
        let grown = std::mem::take(store).decode_onto(text, binary);
        *store = grown.ok_or_else(broken)?;
        let mut file = self.streams.rebuild(store).ok_or_else(broken)?;
        if self.head.unterminated {
            file.pop();
        }
        if *blake3::hash(&file).as_bytes() != self.head.checksum {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a file of the archive did not come back byte for byte",
            ));
        }
        Ok((self.head.name, file))
    }
}

/// The name of the file of `segment`, the next segment of an archive whose earlier segments
/// hold the entries of `store`, which afterwards holds the entries the segment adds, too: what
/// appending needs of the segments an archive has, without unpacking their files, and fetching
/// of the segments its file refers to. `segment` may end after its store frames
/// ([`STORE_FRAMES`]). Fails when
/// the head or the frames of the store are broken, or the segment follows other segments.
pub fn load(segment: &[u8], store: &mut Store) -> io::Result<String> {
    Ok(Frames::new(segment)?.head(store)?.name)
}

/// The name of the file of a segment and the number of the first entry the segment adds to the
/// store, from `start`, the segment up to the end of its head at least ([`HEAD_FRAMES`]).
/// Fails when the start is broken.
pub fn named(start: &[u8]) -> io::Result<(String, usize)> {
    let head = read_head(&Frames::new(start)?.next()?).ok_or_else(broken)?;
    Ok((head.name, head.first))
}

/// How many more bytes of a segment are to be read after `start`, its first bytes, before they
/// hold its magic and its first `frames` frames, or before more can be told; 0 when `start`
/// holds them. Never more than the next frame or the head of the next frame needs, so reading
/// that many never reads past them. Fails when the head of a frame is broken.
pub fn missing(start: &[u8], frames: usize) -> io::Result<usize> {
    let mut at = MAGIC.len();
    for _ in 0..frames {
        let Some(mut rest) = start.get(at..) else {
            let need = at.saturating_add(FRAME_HEAD_MIN);
            return Ok(need.saturating_sub(start.len()));
        };
        let before = rest.len();
        match kept_len(&mut rest) {
            Some(kept) => {
                let head = before.saturating_sub(rest.len());
                at = at.saturating_add(head).saturating_add(kept);
            }
            None if before < FRAME_HEAD_MAX => return Ok(1),
            None => return Err(broken()),
        }
    }
    Ok(at.saturating_sub(start.len()))
}

/// Takes the head of a frame from `rest`: its kind and the length before compression, and
/// gives the length of the bytes it keeps; `None` when `rest` ends first or is broken.
fn kept_len(rest: &mut &[u8]) -> Option<usize> {
    take(rest, 1)?;
    take_len(rest)?;
    take_len(rest)
}

/// Whether `name` is a relative path that stays below the directory it is put in: at least one
/// name and nothing but names and `.`, so that unpacking writes no file elsewhere.
pub fn relative(name: &str) -> bool {
    let mut components = Path::new(name).components();
    let plain = components
        .clone()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
    plain && components.any(|part| matches!(part, Component::Normal(_)))
}

/// The frames of a segment, read one by one.
struct Frames<'a> {
    rest: &'a [u8],
    zstd: zstd::bulk::Decompressor<'static>,
}

impl<'a> Frames<'a> {
    /// The frames of `segment`, after its magic.
    fn new(segment: &'a [u8]) -> io::Result<Self> {
        Ok(Self {
            rest: segment.strip_prefix(MAGIC).ok_or_else(broken)?,
            zstd: pack::decompressor(&[])?,
        })
    }

    /// The next frame, decompressed.
    fn next(&mut self) -> io::Result<Vec<u8>> {
        pack::frame(&mut self.rest, &mut self.zstd, None)?.ok_or_else(broken)
    }

    /// The head, after which the entries the segment adds go to `store`, which must hold the
    /// entries of the segments before it.
    fn head(&mut self, store: &mut Store) -> io::Result<Head> {
        let head = read_head(&self.next()?).ok_or_else(broken)?;
        (head.first == store.len())
            .then_some(())
            .ok_or_else(broken)?;
        let (text, binary) = (self.next()?, self.next()?);
        let grown = std::mem::take(store).decode_onto(&text, &binary);
        *store = grown.ok_or_else(broken)?;
        Ok(head)
    }
}

/// The bytes of `head`: the name, the first entry, the BLAKE3, whether the last line has no
/// newline, and the names of the streams, each name with its length before it.
fn write_head(head: &Head) -> Vec<u8> {
    let mut out = Vec::new();
    put_len(&mut out, head.name.len());
    out.extend_from_slice(head.name.as_bytes());
    put_len(&mut out, head.first);
    out.extend_from_slice(&head.checksum);
    out.push(u8::from(head.unterminated));
    put_len(&mut out, head.streams.len());
    for name in &head.streams {
        put_len(&mut out, name.len());
        out.extend_from_slice(name);
    }
    out
}

/// The head that [`write_head`] wrote, `None` when it is broken, has bytes left or names its
/// file other than by a relative path.
fn read_head(bytes: &[u8]) -> Option<Head> {
    let mut rest = bytes;
    let len = take_len(&mut rest)?;
    let name = String::from_utf8(take(&mut rest, len)?.to_vec()).ok()?;
    let first = take_len(&mut rest)?;
    let checksum = take(&mut rest, HASH)?.try_into().ok()?;
    let unterminated = take(&mut rest, 1)? == [1];
    let mut streams = Vec::new();
    for _ in 0..take_len(&mut rest)? {
        let len = take_len(&mut rest)?;
        streams.push(take(&mut rest, len)?.to_vec());
    }
    let head = Head {
        name,
        first,
        checksum,
        unterminated,
        streams,
    };
    (rest.is_empty() && relative(&head.name)).then_some(head)
}

/// The error of a segment that is broken or out of order.
fn broken() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "not a segment of bench proto append, broken, or out of order",
    )
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use proptest::prelude::*;

    use super::*;

    /// The invented fixtures of `bench/fixtures`, in path order, with their paths.
    const FIXTURES: [(&str, &[u8]); 5] = [
        (
            "agent-a/archive/session-0.jsonl",
            include_bytes!("../../fixtures/agent-a/archive/session-0.jsonl"),
        ),
        (
            "agent-a/session-1.jsonl",
            include_bytes!("../../fixtures/agent-a/session-1.jsonl"),
        ),
        (
            "agent-b/trace-1.jsonl",
            include_bytes!("../../fixtures/agent-b/trace-1.jsonl"),
        ),
        (
            "agent-c/edge-cases.jsonl",
            include_bytes!("../../fixtures/agent-c/edge-cases.jsonl"),
        ),
        (
            "agent-c/timestamps-and-uuids.jsonl",
            include_bytes!("../../fixtures/agent-c/timestamps-and-uuids.jsonl"),
        ),
    ];

    /// The segments of `files` appended in order, a new call (the store read again from the
    /// segments so far, as `bench proto append` does) before every file `calls` marks.
    fn appended(files: &[(String, Vec<u8>)], calls: &[bool]) -> Vec<Vec<u8>> {
        let mut segments: Vec<Vec<u8>> = Vec::new();
        let mut store = Store::default();
        for (at, (name, file)) in files.iter().enumerate() {
            if calls.get(at) == Some(&true) {
                store = Store::default();
                for segment in &segments {
                    load(segment, &mut store).unwrap();
                }
            }
            segments.push(append(name, file, &mut store, pack::LEVEL).unwrap());
        }
        segments
    }

    /// Every segment read in order with one store gives its file back, named as appended.
    fn unpacked(segments: &[Vec<u8>]) -> Vec<(String, Vec<u8>)> {
        let mut store = Store::default();
        segments
            .iter()
            .map(|segment| read(segment, &mut store).unwrap())
            .collect()
    }

    fn fixtures() -> Vec<(String, Vec<u8>)> {
        FIXTURES
            .iter()
            .map(|&(name, file)| (name.to_owned(), file.to_vec()))
            .collect()
    }

    /// The segments of the fixtures, appended in path order, stay as they are
    /// (`tests/golden/proto-segments.txt`: name, bytes and BLAKE3 of each segment).
    #[test]
    fn the_segments_stay_as_they_are() {
        let files = fixtures();
        let segments = appended(&files, &[]);
        let mut lines = String::new();
        for ((name, _), segment) in files.iter().zip(&segments) {
            let hash = blake3::hash(segment);
            writeln!(lines, "{name} {} {hash}", segment.len()).unwrap();
        }
        let golden = include_str!("../../tests/golden/proto-segments.txt");
        assert_eq!(lines, golden);
        assert_eq!(unpacked(&segments), files);
    }

    /// A long string an earlier segment brought is only referred to: a file appended again
    /// adds no entry, so its segment is smaller than the first one.
    #[test]
    fn a_later_segment_refers_to_the_store_of_the_earlier_ones() {
        let prompt = "You are a careful agent. Read every file before you change it.";
        let file = format!("{{\"system\":\"{prompt}{prompt}\"}}\n").into_bytes();
        let files = [("a".to_owned(), file.clone()), ("b".to_owned(), file)];
        let segments = appended(&files, &[]);
        assert!(segments[1].len() < segments[0].len(), "{segments:?}");
        let mut store = Store::default();
        assert_eq!(load(&segments[0], &mut store).unwrap(), "a");
        assert_eq!(store.len(), 1);
        assert_eq!(load(&segments[1], &mut store).unwrap(), "b");
        assert_eq!(store.len(), 1);
        assert_eq!(unpacked(&segments), files);
    }

    #[test]
    fn names_must_be_relative_paths_that_stay_below() {
        for name in ["a", "a/b.jsonl", "./a", "a/./b", "a.."] {
            assert!(relative(name), "{name}");
        }
        for name in ["", ".", "/a", "../a", "a/../b", "a/.."] {
            assert!(!relative(name), "{name}");
        }
        let mut store = Store::default();
        let err = append("../a", b"{}\n", &mut store, pack::LEVEL).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(store, Store::default());
    }

    /// The frames of a segment, decompressed.
    type Raw = Vec<Vec<u8>>;

    /// An edit of the frames of a segment.
    type Edit = Box<dyn FnOnce(&mut Raw)>;

    /// The frames of `segment`, decompressed.
    fn frames_of(segment: &[u8]) -> Raw {
        let mut frames = Frames::new(segment).unwrap();
        let mut all = Vec::new();
        while !frames.rest.is_empty() {
            all.push(frames.next().unwrap());
        }
        all
    }

    /// A segment of `frames`, each kept as zstd or stored.
    fn segment_of(frames: &[Vec<u8>]) -> Vec<u8> {
        let mut zstd = pack::compressor(&[], 1).unwrap();
        let mut segment = MAGIC.to_vec();
        for frame in frames {
            pack::put_zstd_frame(&mut segment, frame, &mut zstd).unwrap();
        }
        segment
    }

    /// The segment of one fixture, with `edit` made to its frames, read with an empty store.
    fn read_edited(edit: impl FnOnce(&mut Vec<Vec<u8>>)) -> io::Result<(String, Vec<u8>)> {
        let (name, file) = FIXTURES[1];
        let segment = append(name, file, &mut Store::default(), pack::LEVEL).unwrap();
        let mut frames = frames_of(&segment);
        edit(&mut frames);
        read(&segment_of(&frames), &mut Store::default())
    }

    /// The head of the fixture segment, with `edit` made to it.
    fn edit_head(edit: impl FnOnce(&mut Head)) -> impl FnOnce(&mut Vec<Vec<u8>>) {
        move |frames| {
            let mut head = read_head(&frames[0]).unwrap();
            edit(&mut head);
            frames[0] = write_head(&head);
        }
    }

    /// Each broken part of a segment is refused as broken, a wrong BLAKE3 as a file that did not
    /// come back.
    #[test]
    fn broken_segments_are_refused() {
        let ok = read_edited(|_| {}).unwrap();
        assert_eq!(ok.0, FIXTURES[1].0);
        let checksum = read_edited(edit_head(|head| head.checksum[0] ^= 1)).unwrap_err();
        assert_eq!(checksum.kind(), io::ErrorKind::InvalidData);
        assert!(checksum.to_string().contains("did not come back"));
        let edits: [Edit; 8] = [
            Box::new(|frames| frames[0].push(0)),
            Box::new(|frames| frames[0] = b"\x01\xff".to_vec()),
            Box::new(edit_head(|head| head.name = "/etc/a".to_owned())),
            Box::new(edit_head(|head| head.first = 1)),
            Box::new(edit_head(|head| head.streams[0] = b"x".to_vec())),
            Box::new(|frames| frames[1] = b"\"no newline\"".to_vec()),
            Box::new(|frames| drop(frames.pop())),
            Box::new(|frames| frames.push(Vec::new())),
        ];
        for edit in edits {
            let err = read_edited(edit).unwrap_err();
            assert_eq!(err.to_string(), broken().to_string());
        }
        let mut store = Store::default();
        let other = read(b"agentar-proto-2\n", &mut store).unwrap_err();
        assert_eq!(other.to_string(), broken().to_string());
        let mut cut = segment_of(&frames_of(&append("a", b"{}\n", &mut store, 1).unwrap()));
        cut.pop();
        assert!(read(&cut, &mut Store::default()).is_err());
    }

    /// A stream whose values the store does not hold is refused: the reference names no entry.
    #[test]
    fn a_reference_without_its_entry_is_refused() {
        let prompt = "x".repeat(80);
        let file = format!("{{\"a\":\"{prompt}\"}}\n").into_bytes();
        let segments = appended(
            &[("a".to_owned(), file.clone()), ("b".to_owned(), file)],
            &[],
        );
        let mut frames = frames_of(&segments[1]);
        let mut head = read_head(&frames[0]).unwrap();
        head.first = 0;
        frames[0] = write_head(&head);
        let err = read(&segment_of(&frames), &mut Store::default()).unwrap_err();
        assert_eq!(err.to_string(), broken().to_string());
    }

    /// A line of JSON with a long string from a small pool, so files share some, or a line that
    /// is not JSON.
    fn line() -> impl Strategy<Value = String> {
        prop_oneof![
            (0_usize..4, 0_u32..1000).prop_map(|(pick, n)| {
                let long = format!("shared string number {pick} ").repeat(4);
                format!("{{\"text\":\"{long}\",\"n\":{n}}}")
            }),
            "[a-z ]{0,80}".prop_map(|text| format!("{{\"note\":\"{text}\"}}")),
            "[a-z{} ]{0,20}",
        ]
    }

    /// A file of such lines, its last line with or without a newline.
    fn file() -> impl Strategy<Value = Vec<u8>> {
        (prop::collection::vec(line(), 0..6), any::<bool>()).prop_map(|(lines, end)| {
            let mut text = lines.join("\n");
            if end && !text.is_empty() {
                text.push('\n');
            }
            text.into_bytes()
        })
    }

    /// The start of `segment` as fetching reads it, on and on as [`missing`] says, up to the
    /// end of its first `frames` frames.
    fn start_of(segment: &[u8], frames: usize) -> Vec<u8> {
        let mut start = Vec::new();
        let mut more = missing(&start, frames).unwrap();
        while more > 0 {
            let end = start.len().saturating_add(more);
            start.extend_from_slice(&segment[start.len()..end]);
            more = missing(&start, frames).unwrap();
        }
        start
    }

    /// File `name` fetched from `segments` as `bench proto fetch` does it: the heads up to its
    /// segment, that segment, and the store frames of the earlier segments it refers to; with
    /// the numbers of those earlier segments.
    fn fetched(segments: &[Vec<u8>], name: &str) -> (Vec<u8>, BTreeSet<usize>) {
        let heads: Vec<(String, usize)> = segments
            .iter()
            .map(|segment| named(&start_of(segment, HEAD_FRAMES)).unwrap())
            .collect();
        let number = heads.iter().position(|(found, _)| found == name).unwrap();
        let firsts: Vec<usize> = heads[..number].iter().map(|&(_, first)| first).collect();
        let parts = Parts::new(&segments[number]).unwrap();
        let earlier = parts.earlier(&firsts);
        let mut store = Store::default();
        for &at in &earlier {
            store.skip_to(firsts[at]);
            load(&start_of(&segments[at], STORE_FRAMES), &mut store).unwrap();
        }
        let (back, file) = parts.fetch(store).unwrap();
        assert_eq!(back, name);
        (file, earlier)
    }

    /// Reading as [`missing`] says stops at the end of the frames asked for: the head, the
    /// store frames, every frame.
    #[test]
    fn missing_reads_no_further_than_the_frames_asked_for() {
        let files = fixtures();
        let segments = appended(&files, &[]);
        let mut store = Store::default();
        for ((name, _), segment) in files.iter().zip(&segments) {
            let all = frames_of(segment);
            let head = start_of(segment, HEAD_FRAMES);
            assert!(segment.starts_with(&head) && head.len() < segment.len());
            assert_eq!(
                (
                    named(&head).unwrap().0,
                    missing(&head, HEAD_FRAMES).unwrap()
                ),
                (name.clone(), 0)
            );
            let start = start_of(segment, STORE_FRAMES);
            assert!(segment.starts_with(&start) && start.len() > head.len());
            assert_eq!(load(&start, &mut store).unwrap(), *name);
            assert_eq!(start_of(segment, all.len()), *segment);
            assert_eq!(missing(segment, HEAD_FRAMES).unwrap(), 0);
        }
        assert_eq!(
            missing(b"", 1).unwrap(),
            MAGIC.len().saturating_add(FRAME_HEAD_MIN)
        );
        let mut start = MAGIC.to_vec();
        start.extend_from_slice(&[1, 0x80]);
        assert_eq!(missing(&start, 1).unwrap(), 1);
        start.extend_from_slice(&[0xff; FRAME_HEAD_MAX]);
        assert_eq!(
            missing(&start, 1).unwrap_err().to_string(),
            broken().to_string()
        );
        assert!(named(b"agentar-proto-2\n").is_err());
    }

    /// A file fetched on its own reads the store of only the earlier segments it refers to;
    /// left out, an entry it needs gives a file that does not come back.
    #[test]
    fn fetching_reads_only_the_segments_a_file_refers_to() {
        let long = |fill: &str| fill.repeat(70);
        let line = |fill: &str| format!("{{\"text\":\"{}\"}}\n", long(fill)).into_bytes();
        let files = [
            ("a".to_owned(), line("a")),
            ("b".to_owned(), line("b")),
            ("c".to_owned(), [line("b"), line("c")].concat()),
            ("d".to_owned(), [line("c"), line("a")].concat()),
        ];
        let segments = appended(&files, &[]);
        let earlier: Vec<Vec<usize>> = files
            .iter()
            .map(|(name, file)| {
                let (back, earlier) = fetched(&segments, name);
                assert_eq!(back, *file);
                earlier.into_iter().collect()
            })
            .collect();
        assert_eq!(earlier, [vec![], vec![], vec![1], vec![0, 2]]);
        let parts = Parts::new(&segments[2]).unwrap();
        let err = parts.fetch(Store::default()).unwrap_err();
        assert!(err.to_string().contains("did not come back"), "{err}");
    }

    /// The lines of `segments` and how many hold `text`, as `bench proto search` counts them,
    /// and the long strings it searched.
    fn searched(segments: &[Vec<u8>], text: &[u8]) -> (u64, u64, usize) {
        let text = Text::new(text);
        let mut found = Vec::new();
        let (mut lines, mut matching) = (0_u64, 0_u64);
        for segment in segments {
            let (more, hits) = search(segment, &text, &mut found).unwrap();
            lines = lines.saturating_add(more);
            matching = matching.saturating_add(hits);
        }
        (lines, matching, found.len())
    }

    /// The reference: every file rebuilt, every line read and split again, and a line counted
    /// when a string value holds `text`, or, when it does not split, the line itself.
    fn rebuilt(segments: &[Vec<u8>], text: &[u8]) -> (u64, u64) {
        let text = Text::new(text);
        let (mut lines, mut matching) = (0_u64, 0_u64);
        for (_, file) in unpacked(segments) {
            for line in file.split_inclusive(|&byte| byte == b'\n') {
                let line = line.strip_suffix(b"\n").unwrap_or(line);
                let hit = super::super::json::split(line).map_or_else(
                    || text.in_line(line),
                    |split| split.values.iter().any(|(_, value)| text.in_value(value)),
                );
                lines = lines.saturating_add(1);
                matching = matching.saturating_add(u64::from(hit));
            }
        }
        (lines, matching)
    }

    /// A line counts by its string values: not by a key, a number or a match across two
    /// values, but by a long string that an earlier segment brought, a UUID from its code and
    /// a line that is not JSON.
    #[test]
    fn a_line_counts_by_its_string_values() {
        let long = "an error long enough for the store of long strings, ".repeat(2);
        let first = format!("{{\"text\":\"{long}\"}}\n{{\"error\":1}}\nnot json, error\n");
        let uuid = "123e4567-e89b-12d3-a456-426614174000";
        let second = format!(
            "{{\"id\":\"{uuid}\",\"x\":\"err\",\"y\":\"or\"}}\n[\"{long}\"]\n{{\"n\":404}}"
        );
        let files = [
            ("a".to_owned(), first.into_bytes()),
            ("b".to_owned(), second.into_bytes()),
        ];
        let segments = appended(&files, &[]);
        assert_eq!(
            Parts::new(&segments[1]).unwrap().earlier(&[0]),
            BTreeSet::from([0])
        );
        let counts = [
            ("error", 3),
            ("4567-e89b", 1),
            ("404", 0),
            ("\"", 0),
            ("", 4),
        ];
        for (text, matching) in counts {
            let counted = searched(&segments, text.as_bytes());
            assert_eq!(counted, (6, matching, 1), "{text}");
            assert_eq!(rebuilt(&segments, text.as_bytes()), (6, matching), "{text}");
        }
    }

    /// A segment searched out of order, or with its store or its skeletons broken, is refused.
    #[test]
    fn searching_refuses_broken_segments() {
        let (name, file) = FIXTURES[1];
        let segment = append(name, file, &mut Store::default(), pack::LEVEL).unwrap();
        let text = Text::new(b"a");
        assert!(search(&segment, &text, &mut Vec::new()).is_ok());
        let edits: [Edit; 3] = [
            Box::new(|_| {}),
            Box::new(|frames| frames[1] = b"\"no newline\"".to_vec()),
            Box::new(|frames| frames[3].extend_from_slice(b"\x00\n")),
        ];
        for (at, edit) in edits.into_iter().enumerate() {
            let mut frames = frames_of(&segment);
            edit(&mut frames);
            let mut found = vec![false; usize::from(at == 0)];
            let err = search(&segment_of(&frames), &text, &mut found).unwrap_err();
            assert_eq!(err.to_string(), broken().to_string());
        }
    }

    proptest! {
        /// Every file fetched on its own from an archive comes back byte for byte.
        #[test]
        fn every_file_fetched_on_its_own_comes_back(
            files in prop::collection::vec(file(), 1..6),
        ) {
            let named: Vec<(String, Vec<u8>)> = files
                .into_iter()
                .enumerate()
                .map(|(at, file)| (format!("dir/file-{at}.jsonl"), file))
                .collect();
            let segments = appended(&named, &[]);
            for (name, file) in &named {
                prop_assert_eq!(&fetched(&segments, name).0, file);
            }
        }

        /// Searching an archive of the fixtures and invented files without rebuilding a line
        /// counts what the reference counts that rebuilds every line, for a text cut from the
        /// files.
        #[test]
        fn searching_counts_what_rebuilding_every_line_counts(
            files in prop::collection::vec(file(), 0..4),
            start in any::<prop::sample::Index>(),
            len in 0_usize..12,
        ) {
            let mut named = fixtures();
            named.extend(
                files
                    .into_iter()
                    .enumerate()
                    .map(|(at, file)| (format!("dir/file-{at}.jsonl"), file)),
            );
            let all: Vec<u8> = named.iter().flat_map(|(_, file)| file.clone()).collect();
            let at = start.index(all.len());
            let text = &all[at..all.len().min(at.saturating_add(len))];
            let segments = appended(&named, &[]);
            let (lines, matching, _) = searched(&segments, text);
            prop_assert_eq!((lines, matching), rebuilt(&segments, text));
        }

        /// Files appended in any split into calls come back byte for byte and give the same
        /// segments as all appended in one call.
        #[test]
        fn any_split_into_calls_gives_the_same_segments(
            files in prop::collection::vec(file(), 1..6),
            calls in prop::collection::vec(any::<bool>(), 6),
        ) {
            let named: Vec<(String, Vec<u8>)> = files
                .into_iter()
                .enumerate()
                .map(|(at, file)| (format!("dir/file-{at}.jsonl"), file))
                .collect();
            let segments = appended(&named, &calls);
            prop_assert_eq!(&segments, &appended(&named, &[]));
            prop_assert_eq!(unpacked(&segments), named);
        }
    }
}
