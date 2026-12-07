//! The prototype as a packer: every stream of [`Streams`] and the [`Store`] compressed with
//! zstd on its own, with or without a dictionary, so that `bench run` measures it next to the
//! other tools. Pure: gets bytes, knows no files. Not the archive format of phase L1.
//!
//! The input is one file, or a tar archive as `bench run` writes one: then the members are its
//! files, and the tar headers, the padding and the end of the archive stay as they are, in a
//! stream of their own. The files are split as one text, each ending with a newline, so the
//! value stream of a path and the store of long strings cover every file, and the code streams
//! carry their state from file to file. Packing rebuilds the input from what it packed and
//! compares; if it does not come back byte for byte, packing fails, so that `bench run` counts
//! it, instead of measuring the input packed unchanged under the name of the prototype.
//!
//! zstd runs as `zstd -19 --long=31` of the baseline does: level 19, long-distance matching
//! and a window of up to 2 GiB (smaller for a smaller stream). The level is a choice of packing
//! only ([`pack`]): unpacking reads every level the same way. Its frames leave out the content
//! size and the dictionary ID: each frame of the prototype states its length, and one
//! dictionary serves every stream. Prototype A with [`Variant::Lz`] packs each frame also with
//! LZMA2 and brotli ([`lz`]) and keeps the smallest, and keeps the store by field path with
//! similar strings next to each other ([`Store::order`], ADR 0030). Prototype 1 with
//! [`Variant::Lines`] takes the line numbers of file views out of the store first (ADR 0041).
//! Prototype 1 with [`Variant::WholeBsc`] or [`Variant::LinesBsc`] codes the frames of the store
//! with the [`Coder`] it is given, bsc, in place of zstd (ADR 0042); this module runs no tool.
//!
//! The packed bytes: the magic of the [`Variant`] (prototype 1, with line numbers taken out, with
//! the store coded by bsc, or A), then frames, each a kind byte ([`STORED`], [`ZSTD`], [`LZMA2`],
//! [`BROTLI`] or [`BSC`]), the length before and the length after compression
//! ([`bytes::put_len`]) and the bytes. The first frame is the index: [`FILE`] or [`TAR`], the
//! number of members and per member its lines and whether its last line has no newline, then
//! the names of the streams. Then the frame of the tar
//! headers, the two of the store (three with deltas: the copies follow; three with line numbers:
//! their descriptions follow) and one per stream, in the order of the index. Unpacking refuses a
//! frame that gives another length than it states, index bytes left over and frames after the
//! last stream; it never reserves more than a frame states.

use std::io;

use zstd::zstd_safe::{CParameter, DParameter};

use super::bytes::{put_len, take, take_len};
use super::lz;
use super::prototype::{Kind, Packed, StreamBytes};
use super::store::Store;
use super::streams::Streams;
use super::timings::{Step, Timer};

/// The zstd level of every stream unless packing is given another.
pub const LEVEL: i32 = 19;
/// The largest zstd window, as `--long=31`: 2 GiB.
const WINDOW_LOG: u32 = 31;
/// The largest dictionary `train` writes: 110 KiB, the default of `zstd --train`.
pub const DICT_BYTES: usize = 112_640;

/// The start of every packed file of prototype 1, with its version.
const MAGIC: &[u8] = b"agentar-proto-2\n";
/// The start of every packed file of prototype 1 with the line numbers of file views taken out
/// of the store, with its version.
const MAGIC_LINES: &[u8] = b"agentar-lines-1\n";
/// The start of every packed file of prototype 1 with the store coded by bsc, with its version.
const MAGIC_BSC: &[u8] = b"agentar-bsc-1\n";
/// The start of every packed file of prototype 1 with the line numbers of file views taken out
/// of the store and the store coded by bsc, with its version.
const MAGIC_LINES_BSC: &[u8] = b"agentar-lines-bsc-1\n";
/// The start of every packed file of prototype A, with its version.
const MAGIC_DELTAS: &[u8] = b"agentar-delta-2\n";
/// The start of every packed file of prototype A with the store ordered and the best LZ method
/// per stream, with its version.
const MAGIC_LZ: &[u8] = b"agentar-lz-2\n";
/// A frame kept as it is: compression would not make it smaller.
const STORED: u8 = 0;
/// A frame compressed with zstd.
const ZSTD: u8 = 1;
/// A frame compressed with LZMA2 ([`lz::lzma2`]).
const LZMA2: u8 = 2;
/// A frame compressed with brotli ([`lz::brotli`]).
const BROTLI: u8 = 3;
/// A frame of the store coded by the [`Coder`] of the variant, bsc (ADR 0042).
const BSC: u8 = 4;
/// The size of a tar block.
const BLOCK: usize = 512;

/// The input was one file.
const FILE: u8 = 0;
/// The input was a tar archive: the frame holds its headers, padding and end.
const TAR: u8 = 1;

/// The coder of the frames of the store in place of zstd, for [`Variant::WholeBsc`] and
/// [`Variant::LinesBsc`]: the external tool bsc (ADR 0042), passed in like the clock, so that
/// this module runs no process.
pub trait Coder {
    /// `bytes` coded.
    fn encode(&self, bytes: &[u8]) -> io::Result<Vec<u8>>;
    /// The bytes that [`Self::encode`] coded to `coded`.
    fn decode(&self, coded: &[u8]) -> io::Result<Vec<u8>>;
}

/// The store coder of a packer that has none: it refuses, so a variant that codes its store
/// outside zstd fails without one.
pub struct NoCoder;

impl Coder for NoCoder {
    fn encode(&self, _bytes: &[u8]) -> io::Result<Vec<u8>> {
        Err(no_coder())
    }

    fn decode(&self, _coded: &[u8]) -> io::Result<Vec<u8>> {
        Err(no_coder())
    }
}

/// The error of [`NoCoder`].
fn no_coder() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "this variant codes its store with bsc, and no store coder was given",
    )
}

/// A stand-in for bsc in tests: zstd at level 1, which packs the store smaller than it is.
#[cfg(test)]
pub struct StandIn;

#[cfg(test)]
impl Coder for StandIn {
    fn encode(&self, bytes: &[u8]) -> io::Result<Vec<u8>> {
        zstd::bulk::compress(bytes, 1)
    }

    fn decode(&self, coded: &[u8]) -> io::Result<Vec<u8>> {
        zstd::stream::decode_all(coded)
    }
}

/// How the frames are coded besides the split: zstd at `level` (none: [`LEVEL`]), and the
/// frames of the store by `store` for a variant that codes them outside zstd.
#[derive(Clone, Copy)]
pub struct Coding<'a> {
    pub level: Option<i32>,
    pub store: &'a dyn Coder,
}

impl Coding<'_> {
    /// zstd at `level` and no store coder.
    pub fn zstd(level: i32) -> Self {
        Coding {
            level: Some(level),
            store: &NoCoder,
        }
    }
}

/// How the long strings of the store are kept and which methods compress the frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    /// Every entry whole, every frame zstd: prototype 1 (ADR 0020).
    Whole,
    /// As [`Self::Whole`], every entry without the line numbers of its file views, which a
    /// stream of their own describes: prototype 1 with `--transforms line-numbers` (ADR 0041).
    Lines,
    /// As [`Self::Whole`], the frames of the store coded by bsc in place of zstd: prototype 1
    /// with `--store-coder bsc` (ADR 0042).
    WholeBsc,
    /// As [`Self::Lines`], the frames of the store coded by bsc in place of zstd: prototype 1
    /// with `--transforms line-numbers --store-coder bsc` (ADR 0042).
    LinesBsc,
    /// An entry close to an earlier one as a delta against it: prototype A (ADR 0029).
    Deltas,
    /// As [`Self::Deltas`], the store by field path and similar strings next to each other,
    /// each frame the smallest of zstd, LZMA2 and brotli: prototype A (ADR 0030).
    Lz,
}

impl Variant {
    /// The start of a packed file.
    fn magic(self) -> &'static [u8] {
        match self {
            Self::Whole => MAGIC,
            Self::Lines => MAGIC_LINES,
            Self::WholeBsc => MAGIC_BSC,
            Self::LinesBsc => MAGIC_LINES_BSC,
            Self::Deltas => MAGIC_DELTAS,
            Self::Lz => MAGIC_LZ,
        }
    }

    /// The prototype 1 variant that packed `packed`, by its magic: [`Self::Lines`],
    /// [`Self::WholeBsc`], [`Self::LinesBsc`] or else [`Self::Whole`], so that unpacking needs
    /// no option.
    pub fn of_prototype_1(packed: &[u8]) -> Self {
        [Self::Lines, Self::WholeBsc, Self::LinesBsc]
            .into_iter()
            .find(|variant| packed.starts_with(variant.magic()))
            .unwrap_or(Self::Whole)
    }

    /// Whether the frames of the store are coded by the [`Coder`] in place of zstd.
    fn codes_store(self) -> bool {
        matches!(self, Self::WholeBsc | Self::LinesBsc)
    }

    /// The streams of `store`, each with the kind it counts for: the text and the binary, with
    /// deltas the copies, with line numbers their descriptions.
    fn encode(self, store: &Store) -> Vec<(Kind, Vec<u8>)> {
        match self {
            Self::Whole | Self::WholeBsc => {
                let (text, binary) = store.encode();
                vec![(Kind::Store, text), (Kind::Store, binary)]
            }
            Self::Lines | Self::LinesBsc => {
                let (text, binary, lines) = store.encode_lines();
                vec![
                    (Kind::Store, text),
                    (Kind::Store, binary),
                    (Kind::LineNumbers, lines),
                ]
            }
            Self::Deltas | Self::Lz => {
                let (text, binary, copies) = store.encode_deltas();
                vec![
                    (Kind::Store, text),
                    (Kind::Store, binary),
                    (Kind::Store, copies),
                ]
            }
        }
    }

    /// The store from the next frames: two, or three with deltas or line numbers; timed by
    /// `timer` for prototype 1 ([`Store::decode`]).
    fn decode(
        self,
        frames: &mut impl Iterator<Item = Vec<u8>>,
        timer: &mut Timer,
    ) -> Option<Store> {
        let (text, binary) = (frames.next()?, frames.next()?);
        match self {
            Self::Whole | Self::WholeBsc => Store::decode(&text, &binary, timer),
            Self::Lines | Self::LinesBsc => {
                Store::decode_lines(&text, &binary, &frames.next()?, timer)
            }
            Self::Deltas | Self::Lz => Store::decode_deltas(&text, &binary, &frames.next()?),
        }
    }
}

/// An input split for packing.
struct Split {
    /// [`FILE`] or [`TAR`].
    shape: u8,
    /// The tar headers, padding and end; empty for one file.
    frame: Vec<u8>,
    /// Per file: its lines, and whether its last line has no newline.
    members: Vec<(usize, bool)>,
    streams: Streams,
    store: Store,
}

impl Split {
    /// Splits `input`: as a tar archive when it is one, else as one file; with [`Variant::Lz`]
    /// the store in the order of [`Store::order`].
    fn new(input: &[u8], variant: Variant) -> Self {
        Self::timed(input, variant, &mut Timer::off())
    }

    /// [`Self::new`], timed by `timer`: the members joined to one text as [`Step::Split`], the
    /// text as [`Streams::split_timed`] says.
    fn timed(input: &[u8], variant: Variant, timer: &mut Timer) -> Self {
        let (shape, frame, files) = match tar_split(input) {
            Some((frame, files)) => (TAR, frame, files),
            None => (FILE, Vec::new(), vec![input]),
        };
        let mut text = Vec::with_capacity(input.len());
        let mut members = Vec::with_capacity(files.len());
        for file in files {
            text.extend_from_slice(file);
            let unterminated = !file.is_empty() && !file.ends_with(b"\n");
            if unterminated {
                text.push(b'\n');
            }
            let lines = file.split_inclusive(|&byte| byte == b'\n').count();
            members.push((lines, unterminated));
        }
        let mut store = Store::default();
        timer.lap(Step::Split);
        let mut streams = Streams::split_timed(&text, &mut store, timer);
        if variant == Variant::Lz {
            let new;
            (store, new) = store.reordered(&store.order(&streams.groups()));
            streams.renumber(&new);
        }
        Self {
            shape,
            frame,
            members,
            streams,
            store,
        }
    }
}

/// Packs `input`, its long strings kept as `variant` says, each stream compressed with `dict`
/// (none when empty) by zstd at `level`, and counts the bytes of each frame, its kind byte and
/// lengths included, for the kind of stream it holds; the magic counts for the index.
pub fn pack(input: &[u8], dict: &[u8], variant: Variant, level: i32) -> io::Result<Packed> {
    pack_timed(input, dict, variant, Coding::zstd(level), &mut Timer::off())
}

/// [`pack`] coded as `coding` says, timed by `timer` ([`super::timings::PACK`]): the split as
/// [`Split::timed`] says, the store written as its streams as [`Step::Base64`], the index and
/// every frame as [`Step::Compress`], and unpacking it again to compare as [`Step::Check`].
pub fn pack_timed(
    input: &[u8],
    dict: &[u8],
    variant: Variant,
    coding: Coding,
    timer: &mut Timer,
) -> io::Result<Packed> {
    let split = Split::timed(input, variant, timer);
    let packed = encode(&split, dict, variant, coding, timer)?;
    let checked = checked(input, packed, dict, variant, coding.store);
    timer.lap(Step::Check);
    checked
}

/// `packed` when it unpacks to `input`; else the error of the store coder, or an error that
/// the split did not give the input back.
fn checked(
    input: &[u8],
    packed: Packed,
    dict: &[u8],
    variant: Variant,
    store: &dyn Coder,
) -> io::Result<Packed> {
    match unpack_timed(&packed.bytes, dict, variant, store, &mut Timer::off()) {
        Ok(back) if back == input => Ok(packed),
        Err(err) if err.kind() != io::ErrorKind::InvalidData => Err(err),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the split did not give the input back byte for byte",
        )),
    }
}

/// The input that [`pack`] packed with the same `dict` and `variant`.
pub fn unpack(packed: &[u8], dict: &[u8], variant: Variant) -> io::Result<Vec<u8>> {
    unpack_timed(packed, dict, variant, &NoCoder, &mut Timer::off())
}

/// [`unpack`], the frames of the store decoded by `store` when `variant` codes them outside
/// zstd, timed by `timer` ([`super::timings::UNPACK`]): every frame as [`Step::Decompress`],
/// the store as [`Store::decode`] says, the rest as [`Step::Join`] and the values as
/// [`Streams::rebuild_timed`] says.
pub fn unpack_timed(
    packed: &[u8],
    dict: &[u8],
    variant: Variant,
    store: &dyn Coder,
    timer: &mut Timer,
) -> io::Result<Vec<u8>> {
    let broken = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "not a packed file of bench proto, or broken",
        )
    };
    let mut rest = packed.strip_prefix(variant.magic()).ok_or_else(broken)?;
    let mut decompressor = decompressor(dict)?;
    let store = variant.codes_store().then_some(store);
    let mut frames = Vec::new();
    while !rest.is_empty() {
        frames.push(frame(&mut rest, &mut decompressor, store)?.ok_or_else(broken)?);
    }
    timer.lap(Step::Decompress);
    join(frames, variant, timer).ok_or_else(broken)
}

/// A dictionary for the streams of `samples`, their long strings kept as `variant` says, at
/// most [`DICT_BYTES`]; empty when zstd finds the samples too few or too small for one.
pub fn train(samples: &[Vec<u8>], variant: Variant) -> Vec<u8> {
    let mut parts: Vec<Vec<u8>> = Vec::new();
    for sample in samples {
        let split = Split::new(sample, variant);
        parts.extend(
            variant
                .encode(&split.store)
                .into_iter()
                .map(|(_, bytes)| bytes),
        );
        parts.extend(
            split
                .streams
                .parts()
                .into_iter()
                .map(|(_, bytes)| bytes.to_vec()),
        );
    }
    parts.retain(|part| !part.is_empty());
    zstd::dict::from_samples(&parts, DICT_BYTES).unwrap_or_default()
}

/// The packed bytes of `split`, coded as `coding` says, counted by kind of stream; timed as
/// [`pack_timed`] says.
fn encode(
    split: &Split,
    dict: &[u8],
    variant: Variant,
    coding: Coding,
    timer: &mut Timer,
) -> io::Result<Packed> {
    let store = variant.encode(&split.store);
    timer.lap(Step::Base64);
    let index = index(split);
    let mut compressor = compressor(dict, coding.level.unwrap_or(LEVEL))?;
    let mut out = variant.magic().to_vec();
    let mut streams = StreamBytes::default();
    streams.add(Kind::Index, out.len());
    for (stream, _, bytes) in frames(split, &index, &store) {
        let start = out.len();
        let mut best = (STORED, bytes.to_vec());
        let tried = candidates(variant, stream, bytes, &mut compressor, coding.store)?;
        for candidate in tried {
            if candidate.1.len() < best.1.len() {
                best = candidate;
            }
        }
        put_frame(&mut out, best.0, bytes.len(), &best.1);
        streams.add(stream, out.len().saturating_sub(start));
    }
    timer.lap(Step::Compress);
    Ok(Packed {
        bytes: out,
        streams,
    })
}

/// Writes a frame of `kind` to `out`: the kind byte, the length `len` before and the length
/// after compression, and the `kept` bytes.
fn put_frame(out: &mut Vec<u8>, kind: u8, len: usize, kept: &[u8]) {
    out.push(kind);
    put_len(out, len);
    put_len(out, kept.len());
    out.extend_from_slice(kept);
}

/// Writes a frame of `bytes` to `out`, compressed by `zstd`, or stored when that is not
/// smaller: a frame as prototype 1 writes one, for the segments of [`super::segment`].
pub fn put_zstd_frame(
    out: &mut Vec<u8>,
    bytes: &[u8],
    zstd: &mut zstd::bulk::Compressor,
) -> io::Result<()> {
    let compressed = zstd.compress(bytes)?;
    if compressed.len() < bytes.len() {
        put_frame(out, ZSTD, bytes.len(), &compressed);
    } else {
        put_frame(out, STORED, bytes.len(), bytes);
    }
    Ok(())
}

/// `bytes` of a frame of `kind`, coded by each method `variant` tries on it, with the kind byte
/// of the method: `store` for the store of a variant that codes it outside zstd, else `zstd`,
/// and with [`Variant::Lz`] also LZMA2 and brotli.
fn candidates(
    variant: Variant,
    kind: Kind,
    bytes: &[u8],
    zstd: &mut zstd::bulk::Compressor,
    store: &dyn Coder,
) -> io::Result<Vec<(u8, Vec<u8>)>> {
    if kind == Kind::Store && variant.codes_store() {
        return Ok(vec![(BSC, store.encode(bytes)?)]);
    }
    let mut candidates = vec![(ZSTD, zstd.compress(bytes)?)];
    if variant == Variant::Lz {
        candidates.push((LZMA2, lz::lzma2(bytes)?));
        candidates.push((BROTLI, lz::brotli(bytes)?));
    }
    Ok(candidates)
}

/// Calls `visit` with every stream of `input` as prototype 1 splits it, with the kind of stream
/// it holds and its name in the index (empty for the index, the tar headers and the store), in
/// the order of its packed file: the bytes [`pack`] compresses frame by frame.
pub fn each_stream(
    input: &[u8],
    mut visit: impl FnMut(Kind, &[u8], &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let split = Split::new(input, Variant::Whole);
    let index = index(&split);
    let store = Variant::Whole.encode(&split.store);
    for (kind, name, bytes) in frames(&split, &index, &store) {
        visit(kind, &name, bytes)?;
    }
    Ok(())
}

/// The zstd compressor of every frame: `level`, long-distance matching and a window of up to
/// 2 GiB, `dict` (none when empty), no content size and no dictionary ID in the frame.
pub fn compressor(dict: &[u8], level: i32) -> io::Result<zstd::bulk::Compressor<'static>> {
    let mut compressor = zstd::bulk::Compressor::with_dictionary(level, dict)?;
    for parameter in [
        CParameter::EnableLongDistanceMatching(true),
        CParameter::WindowLog(WINDOW_LOG),
        CParameter::ContentSizeFlag(false),
        CParameter::DictIdFlag(false),
    ] {
        compressor.set_parameter(parameter)?;
    }
    Ok(compressor)
}

/// The zstd decompressor of every frame: `dict` (none when empty) and a window of up to 2 GiB.
pub fn decompressor(dict: &[u8]) -> io::Result<zstd::bulk::Decompressor<'static>> {
    let mut decompressor = zstd::bulk::Decompressor::with_dictionary(dict)?;
    decompressor.set_parameter(DParameter::WindowLogMax(WINDOW_LOG))?;
    Ok(decompressor)
}

/// The index of `split`: its shape, per member its lines and whether its last line has no
/// newline, then the names of the streams.
fn index(split: &Split) -> Vec<u8> {
    let mut index = vec![split.shape];
    put_len(&mut index, split.members.len());
    for &(lines, unterminated) in &split.members {
        put_len(&mut index, lines);
        index.push(u8::from(unterminated));
    }
    let parts = split.streams.parts();
    put_len(&mut index, parts.len());
    for (name, _) in &parts {
        put_len(&mut index, name.len());
        index.extend_from_slice(name);
    }
    index
}

/// The frames of `split` before compression, each with the kind of stream it holds and its
/// name in the index (empty for the frames before the streams), in the order of the packed
/// file: the index, the tar headers, the store, then every stream.
fn frames<'a>(
    split: &'a Split,
    index: &'a [u8],
    store: &'a [(Kind, Vec<u8>)],
) -> Vec<(Kind, Vec<u8>, &'a [u8])> {
    let fixed = [(Kind::Index, index), (Kind::Tar, split.frame.as_slice())];
    fixed
        .into_iter()
        .chain(store.iter().map(|(kind, bytes)| (*kind, bytes.as_slice())))
        .map(|(kind, bytes)| (kind, Vec::new(), bytes))
        .chain(
            split
                .streams
                .parts()
                .into_iter()
                .map(|(name, bytes)| (kind_of(&name), name, bytes)),
        )
        .collect()
}

/// The kind of the stream of a part named by [`Streams::parts`].
fn kind_of(name: &[u8]) -> Kind {
    match name.first() {
        Some(b's') => Kind::Skeleton,
        Some(b'f') => Kind::Fallback,
        Some(b'v') => Kind::Values,
        _ => Kind::Codes,
    }
}

/// Takes the next frame from `rest` and decompresses it, a frame of [`BSC`] with `store`:
/// `Ok(None)` when it is broken or there is no `store` for it, an error when zstd or `store`
/// refuses it or the length it names cannot be reserved. The length comes from the file: it is
/// reserved, not filled, so only what zstd writes takes memory.
pub fn frame(
    rest: &mut &[u8],
    decompressor: &mut zstd::bulk::Decompressor,
    store: Option<&dyn Coder>,
) -> io::Result<Option<Vec<u8>>> {
    let Some((kind, len, kept)) = raw_frame(rest) else {
        return Ok(None);
    };
    Ok(match kind {
        STORED => (kept.len() == len).then(|| kept.to_vec()),
        ZSTD => {
            let mut bytes = Vec::new();
            bytes.try_reserve_exact(len).map_err(io::Error::other)?;
            decompressor.decompress_to_buffer(kept, &mut bytes)?;
            (bytes.len() == len).then_some(bytes)
        }
        LZMA2 => lz::unlzma2(kept, len)?,
        BROTLI => lz::unbrotli(kept, len)?,
        BSC => match store {
            Some(coder) => Some(coder.decode(kept)?).filter(|bytes| bytes.len() == len),
            None => None,
        },
        _ => None,
    })
}

/// The kind, the length before compression and the bytes of the next frame of `input`.
fn raw_frame<'a>(input: &mut &'a [u8]) -> Option<(u8, usize, &'a [u8])> {
    let kind = *take(input, 1)?.first()?;
    let len = take_len(input)?;
    let kept_len = take_len(input)?;
    Some((kind, len, take(input, kept_len)?))
}

/// The input from its frames, `None` when they do not fit together: the index has bytes left or
/// there are frames it does not name. Timed as [`unpack_timed`] says.
fn join(frames: Vec<Vec<u8>>, variant: Variant, timer: &mut Timer) -> Option<Vec<u8>> {
    let mut frames = frames.into_iter();
    let index = frames.next()?;
    let tar_frame = frames.next()?;
    let store = variant.decode(&mut frames, timer)?;
    let (shape, members, names) = read_index(&index)?;
    let mut parts = Vec::with_capacity(names.len());
    for name in names {
        parts.push((name, frames.next()?));
    }
    frames.next().is_none().then_some(())?;
    let text = Streams::from_parts(parts)?.rebuild_timed(&store, timer)?;
    let files = cut(&text, &members)?;
    let joined = match shape {
        FILE => files.into_iter().next(),
        TAR => tar_join(&tar_frame, files),
        _ => None,
    };
    timer.lap(Step::Join);
    joined
}

/// The members of a split.
type Members = Vec<(usize, bool)>;

/// What `index` says: the shape, per member its lines and whether its last line has no
/// newline, and the names of the streams; `None` when it is broken or has bytes left.
fn read_index(index: &[u8]) -> Option<(u8, Members, Vec<Vec<u8>>)> {
    let mut rest = index;
    let shape = take(&mut rest, 1)?.first().copied()?;
    let mut members = Vec::new();
    for _ in 0..take_len(&mut rest)? {
        let lines = take_len(&mut rest)?;
        let unterminated = take(&mut rest, 1)? == [1];
        members.push((lines, unterminated));
    }
    let mut names = Vec::new();
    for _ in 0..take_len(&mut rest)? {
        let len = take_len(&mut rest)?;
        names.push(take(&mut rest, len)?.to_vec());
    }
    rest.is_empty().then_some((shape, members, names))
}

/// Frames with their kind and their name in the index.
pub type Named = Vec<(Kind, Vec<u8>, Vec<u8>)>;

/// The frames of `input` before compression as prototype 1 splits it, for prototype B
/// ([`super::mixing`]): the index, and every frame after it with its kind and its name in the
/// index, in the order of [`frames`].
pub fn split(input: &[u8]) -> (Vec<u8>, Named) {
    let split = Split::new(input, Variant::Whole);
    let index = index(&split);
    let store = Variant::Whole.encode(&split.store);
    let frames = frames(&split, &index, &store)
        .into_iter()
        .skip(1)
        .map(|(kind, name, bytes)| (kind, name, bytes.to_vec()))
        .collect();
    (index, frames)
}

/// The kind and name of every frame after `index` that [`split`] gave with it, in order;
/// `None` when the index is broken.
pub fn frames_after(index: &[u8]) -> Option<Vec<(Kind, Vec<u8>)>> {
    let (_, _, names) = read_index(index)?;
    let fixed = [Kind::Tar, Kind::Store, Kind::Store].map(|kind| (kind, Vec::new()));
    let parts = names.into_iter().map(|name| (kind_of(&name), name));
    Some(fixed.into_iter().chain(parts).collect())
}

/// The input from the frames that [`split`] gave, the index first; `None` when they do not
/// fit together.
pub fn rebuild(frames: Vec<Vec<u8>>) -> Option<Vec<u8>> {
    join(frames, Variant::Whole, &mut Timer::off())
}

/// The files of `text` by their lines, without the newline added to an unterminated one.
fn cut(text: &[u8], members: &[(usize, bool)]) -> Option<Vec<Vec<u8>>> {
    let mut lines = text.split_inclusive(|&byte| byte == b'\n');
    let mut files = Vec::with_capacity(members.len());
    for &(count, unterminated) in members {
        let mut file = Vec::new();
        for _ in 0..count {
            file.extend_from_slice(lines.next()?);
        }
        if unterminated {
            file.pop();
        }
        files.push(file);
    }
    lines.next().is_none().then_some(files)
}

/// What a tar header says: the size of the entry and whether it is a regular file. `None` for
/// the end of the archive (a block of zeros) or a header this prototype does not read.
fn tar_entry(header: &[u8; BLOCK]) -> Option<(usize, bool)> {
    if header.get(257..262) != Some(b"ustar") {
        return None;
    }
    let field = header.get(124..136)?;
    let digits = field.get(field.iter().position(|&byte| byte != b' ')?..)?;
    let end = digits
        .iter()
        .position(|&byte| byte == 0 || byte == b' ')
        .unwrap_or(digits.len());
    let size = usize::from_str_radix(std::str::from_utf8(digits.get(..end)?).ok()?, 8).ok()?;
    let regular = matches!(header.get(156), Some(b'0' | 0));
    Some((size, regular))
}

/// The tar headers, padding and end of `input`, and its regular files; `None` when `input`
/// is not a tar archive this prototype reads.
fn tar_split(input: &[u8]) -> Option<(Vec<u8>, Vec<&[u8]>)> {
    let mut frame = Vec::new();
    let mut files = Vec::new();
    let mut rest = input;
    while let Some((header, after)) = rest.split_first_chunk::<BLOCK>() {
        let Some((size, regular)) = tar_entry(header) else {
            break;
        };
        let padded = size.checked_next_multiple_of(BLOCK)?;
        let (content, padding) = after.get(..padded)?.split_at_checked(size)?;
        frame.extend_from_slice(header);
        if regular {
            files.push(content);
        } else {
            frame.extend_from_slice(content);
        }
        frame.extend_from_slice(padding);
        rest = after.get(padded..)?;
    }
    if frame.is_empty() {
        return None;
    }
    frame.extend_from_slice(rest);
    Some((frame, files))
}

/// The tar archive of `frame` with `files` in place of its regular files.
fn tar_join(frame: &[u8], files: Vec<Vec<u8>>) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(frame.len());
    let mut files = files.into_iter();
    let mut rest = frame;
    while let Some((header, after)) = rest.split_first_chunk::<BLOCK>() {
        let Some((size, regular)) = tar_entry(header) else {
            break;
        };
        out.extend_from_slice(header);
        let mut kept = size.checked_next_multiple_of(BLOCK)?;
        if regular {
            let file = files.next()?;
            (file.len() == size).then_some(())?;
            out.extend_from_slice(&file);
            kept = kept.saturating_sub(size);
        }
        out.extend_from_slice(after.get(..kept)?);
        rest = after.get(kept..)?;
    }
    out.extend_from_slice(rest);
    files.next().is_none().then_some(out)
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use proptest::prelude::*;

    use super::super::prototype::{Name, Prototype, StoreCoder, Transform};
    use super::super::timings::{PACK, UNPACK};
    use super::*;

    /// Where the index starts in a packed file: after the magic and the kind and the two
    /// lengths of its frame, each one byte.
    const INDEX: usize = MAGIC.len() + 3;

    /// Invented log lines: shared long strings, base64, UUIDs, timestamps and a line that is
    /// not JSON.
    fn log(file: usize) -> Vec<u8> {
        let prompt =
            "You are a careful agent. Read every file before you change it and run the tests.";
        let image = "aGk1".repeat(40);
        let mut out = String::new();
        for line in 0..30 {
            writeln!(
                out,
                "{{\"id\":\"5b1c{file:04}-0000-4000-8000-{line:012}\",\"at\":\"2026-12-04T10:{line:02}:00Z\",\"system\":\"{prompt}\",\"n\":{line}}}",
            )
            .unwrap();
        }
        writeln!(
            out,
            "{{\"image\":\"data:image/png;base64,{image}\"}}\nnot json {file}"
        )
        .unwrap();
        out.into_bytes()
    }

    /// A tar block of `size` bytes holding `text` at `at`.
    fn put(block: &mut [u8], at: usize, text: &[u8]) {
        block[at..][..text.len()].copy_from_slice(text);
    }

    /// A ustar archive of `entries` (type flag, content) as `bench run` writes one, with a
    /// directory entry and a long-name entry where the type flag says so.
    fn tar(entries: &[(u8, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        for (index, &(flag, content)) in entries.iter().enumerate() {
            let mut header = [0_u8; BLOCK];
            put(&mut header, 0, format!("file-{index}").as_bytes());
            put(
                &mut header,
                124,
                format!("{:011o}\0", content.len()).as_bytes(),
            );
            put(&mut header, 156, &[flag]);
            put(&mut header, 257, b"ustar\x0000");
            out.extend_from_slice(&header);
            out.extend_from_slice(content);
            out.resize(out.len().next_multiple_of(BLOCK), 0);
        }
        out.extend_from_slice(&[0; 1024]);
        out
    }

    /// The bytes of `input` packed with `dict` by prototype 1, after checking that every
    /// variant gives it back and counts every packed byte.
    fn round_trip(input: &[u8], dict: &[u8]) -> Vec<u8> {
        let mut whole = Vec::new();
        for variant in [Variant::Lz, Variant::Deltas, Variant::Lines, Variant::Whole] {
            let packed = pack(input, dict, variant, LEVEL).unwrap();
            assert_eq!(unpack(&packed.bytes, dict, variant).unwrap(), input);
            assert_eq!(
                packed.streams.total(),
                u64::try_from(packed.bytes.len()).unwrap()
            );
            whole = packed.bytes;
        }
        whole
    }

    /// The shape the index of `packed` names, read as `unpack` reads it.
    fn shape(packed: &[u8], dict: &[u8]) -> u8 {
        let mut rest = packed.strip_prefix(MAGIC).unwrap();
        let mut decompressor = zstd::bulk::Decompressor::with_dictionary(dict).unwrap();
        frame(&mut rest, &mut decompressor, None).unwrap().unwrap()[0]
    }

    /// The invented fixtures of `bench/fixtures`, in path order.
    const FIXTURES: [&[u8]; 5] = [
        include_bytes!("../../fixtures/agent-a/archive/session-0.jsonl"),
        include_bytes!("../../fixtures/agent-a/session-1.jsonl"),
        include_bytes!("../../fixtures/agent-b/trace-1.jsonl"),
        include_bytes!("../../fixtures/agent-c/edge-cases.jsonl"),
        include_bytes!("../../fixtures/agent-c/timestamps-and-uuids.jsonl"),
    ];

    /// Every fixture and a tar archive of all of them are packed as split streams, with and
    /// without a dictionary trained on them, never refused.
    #[test]
    fn the_fixtures_are_packed_as_streams() {
        let samples: Vec<Vec<u8>> = FIXTURES.iter().map(|file| file.to_vec()).collect();
        let dict = train(&samples, Variant::Whole);
        assert_ne!(dict, Vec::<u8>::new());
        assert_ne!(train(&samples, Variant::Deltas), Vec::<u8>::new());
        let entries: Vec<(u8, &[u8])> = FIXTURES.iter().map(|&file| (b'0', file)).collect();
        let archive = tar(&entries);
        for dict in [&[][..], &dict] {
            for file in FIXTURES {
                assert_eq!(shape(&round_trip(file, dict), dict), FILE);
            }
            assert_eq!(shape(&round_trip(&archive, dict), dict), TAR);
        }
        // Every kind of stream holds bytes of the tar archive, the line numbers only with
        // them taken out; for one file the tar frame is empty, only its kind byte and two
        // lengths.
        let streams = pack(&archive, &[], Variant::Lines, LEVEL).unwrap().streams;
        assert!(streams.list().iter().all(|&bytes| bytes > 0), "{streams:?}");
        let streams = pack(&archive, &[], Variant::Whole, LEVEL).unwrap().streams;
        assert_eq!(streams.line_numbers, 0);
        assert_eq!(
            pack(FIXTURES[0], &[], Variant::Whole, LEVEL)
                .unwrap()
                .streams
                .tar,
            3
        );
    }

    /// Whether each of `steps` took time on `timer`, by name.
    fn timed(timer: &Timer, steps: &[Step]) -> Vec<(&'static str, bool)> {
        let timings = timer.timings(steps);
        timings
            .steps
            .iter()
            .map(|timed| (timed.step, timed.seconds > 0.0))
            .collect()
    }

    /// Timed, prototype 1 laps every step between reading and writing, on a clock that moves
    /// on at every read, and packs and unpacks the same bytes as untimed.
    #[test]
    fn prototype_1_times_every_step_between_reading_and_writing() {
        for variant in [Variant::Whole, Variant::Lines] {
            times_every_step(variant);
        }
    }

    /// Prototype 1 as `variant` laps every step.
    fn times_every_step(variant: Variant) {
        let files = [log(0), views(1)];
        let archive = tar(&[(b'0', &files[0]), (b'0', &files[1])]);
        let ticks = std::cell::Cell::new(0_u64);
        let clock = || {
            ticks.set(ticks.get().saturating_add(1));
            std::time::Duration::from_secs(ticks.get())
        };
        let mut timer = Timer::on(&clock);
        let coding = Coding::zstd(LEVEL);
        let packed = pack_timed(&archive, &[], variant, coding, &mut timer).unwrap();
        assert_eq!(packed, pack(&archive, &[], variant, LEVEL).unwrap());
        let mut own = vec![("read", false)];
        own.extend(
            [
                "split", "codes", "store", "checksum", "base64", "compress", "check",
            ]
            .map(|step| (step, true)),
        );
        own.push(("write", false));
        assert_eq!(timed(&timer, &PACK), own);
        let mut timer = Timer::on(&clock);
        let back = unpack_timed(&packed.bytes, &[], variant, &NoCoder, &mut timer).unwrap();
        assert_eq!(back, archive);
        let mut own = vec![("read", false)];
        own.extend(["decompress", "base64", "store", "join", "codes"].map(|step| (step, true)));
        own.extend([("checksum", false), ("write", false)]);
        assert_eq!(timed(&timer, &UNPACK), own);
    }

    /// Invented log lines in which an agent reads a file, edits it and reads it again, and a
    /// test run repeats with one more line of output: long strings close to earlier ones.
    fn edits(file: usize) -> Vec<u8> {
        let source: Vec<String> = (0..40)
            .map(|line| format!("fn step_{line}() -> u32 {{ compute({line}, {file}) }}\\n"))
            .collect();
        let mut out = String::new();
        for round in 0_usize..4 {
            let mut edited = source.clone();
            edited[round.saturating_mul(9)] =
                format!("fn step_{round}() -> u32 {{ changed({round}) }}\\n");
            let report: Vec<String> = (0..=round)
                .map(|test| format!("test case_{test} ... ok, took {test} ms\\n"))
                .collect();
            let report = report.concat();
            writeln!(
                out,
                "{{\"tool\":\"read\",\"output\":\"{}\"}}\n{{\"tool\":\"test\",\"output\":\"running 40 tests\\n{report}\"}}",
                edited.concat(),
            )
            .unwrap();
        }
        out.into_bytes()
    }

    /// Invented log lines in which an agent reads one file three times with line numbers, in
    /// the forms of ADR 0041 (`cat -n`, no padding with an arrow, no padding with the arrow as
    /// an escape), and once without, then runs `grep -n`, whose numbers stay.
    fn views(file: usize) -> Vec<u8> {
        let source: Vec<String> = (0..30)
            .map(|line| format!("let value_{line} = compute({line}, {file});"))
            .collect();
        let escaped_arrow = format!("{}u2192", '\\');
        let forms: [&dyn Fn(usize) -> String; 4] = [
            &|number| format!("{number:>6}\\t"),
            &|number| format!("{number}\u{2192}"),
            &|number| format!("{number}{escaped_arrow}"),
            &|number| format!("{number}:"),
        ];
        let mut out = String::new();
        for form in forms {
            let shown: Vec<String> = (1..)
                .zip(&source)
                .map(|(number, line)| format!("{}{line}\\n", form(number)))
                .collect();
            writeln!(
                out,
                "{{\"tool\":\"read\",\"output\":\"{}\"}}",
                shown.concat()
            )
            .unwrap();
        }
        let plain: Vec<String> = source.iter().map(|line| format!("{line}\\n")).collect();
        writeln!(
            out,
            "{{\"tool\":\"read\",\"output\":\"{}\"}}",
            plain.concat()
        )
        .unwrap();
        out.into_bytes()
    }

    /// The packed size and BLAKE3 of every fixture, of invented edits and of a tar archive of
    /// all of them, without and with a dictionary trained on them, one line each, packed
    /// through the interface of the prototypes by the prototype `name`.
    fn packed_lines(name: Name) -> String {
        let edited = edits(1);
        packed_with(name.prototype(), (name != Name::Zstd).then_some(&edited))
    }

    /// The lines of [`packed_lines`] for `prototype`, with `extra` as one more file; a store
    /// coded outside zstd is coded by [`StandIn`].
    fn packed_with(prototype: &dyn Prototype, extra: Option<&Vec<u8>>) -> String {
        let samples: Vec<Vec<u8>> = FIXTURES.iter().map(|file| file.to_vec()).collect();
        let dict = prototype.train(&samples);
        let mut files = FIXTURES.to_vec();
        files.extend(extra.map(Vec::as_slice));
        let entries: Vec<(u8, &[u8])> = files.iter().map(|&file| (b'0', file)).collect();
        let archive = tar(&entries);
        let mut inputs: Vec<(String, &[u8])> = files
            .iter()
            .enumerate()
            .map(|(index, &file)| (format!("fixture-{index}"), file))
            .collect();
        inputs.push(("tar".to_owned(), &archive));
        let mut out = format!("dictionary {} {}\n", dict.len(), blake3::hash(&dict));
        for (name, dict) in [("none", &[][..]), ("trained", &dict)] {
            for (input, bytes) in &inputs {
                let off = &mut Timer::off();
                let coding = Coding {
                    level: None,
                    store: &StandIn,
                };
                let packed = prototype.pack(bytes, dict, coding, off).unwrap();
                let back = prototype.unpack(&packed.bytes, dict, &StandIn, off);
                assert_eq!(back.unwrap(), *bytes);
                let packed = packed.bytes;
                let hash = blake3::hash(&packed);
                writeln!(out, "{input} {name} {} {hash}", packed.len()).unwrap();
            }
        }
        out
    }

    /// The bytes prototype 1 packs stay as they are (`tests/golden/proto-packed.txt`), also
    /// with line numbers taken out (`tests/golden/proto-lines-packed.txt`, invented file views
    /// as `fixture-5`) and with the store coded by a stand-in for bsc
    /// (`tests/golden/proto-bsc-packed.txt`), and so do those of prototype A
    /// (`tests/golden/proto-delta-packed.txt` and `tests/golden/proto-lz-packed.txt`, the
    /// invented edits as `fixture-5`).
    #[test]
    fn the_packed_bytes_stay_as_they_are() {
        let golden = include_str!("../../tests/golden/proto-packed.txt");
        assert_eq!(packed_lines(Name::Zstd), golden);
        let lines = Name::Zstd.with(Some(Transform::LineNumbers), None).unwrap();
        let golden = include_str!("../../tests/golden/proto-lines-packed.txt");
        assert_eq!(packed_with(lines, Some(&views(1))), golden);
        let bsc = Name::Zstd.with(None, Some(StoreCoder::Bsc)).unwrap();
        let golden = include_str!("../../tests/golden/proto-bsc-packed.txt");
        assert_eq!(packed_with(bsc, None), golden);
        let golden = include_str!("../../tests/golden/proto-delta-packed.txt");
        assert_eq!(packed_lines(Name::Delta), golden);
        let golden = include_str!("../../tests/golden/proto-lz-packed.txt");
        assert_eq!(packed_lines(Name::Lz), golden);
    }

    /// With [`Variant::Lz`] the store holds the same entries as with deltas, in the order of
    /// [`Store::order`], and the value streams refer to them there; each frame is the smallest
    /// of the methods, and packing gives the input back.
    #[test]
    fn the_lz_variant_orders_the_store_and_takes_the_smallest_frame() {
        let input = tar(&[(b'0', &edits(1)), (b'0', &log(2)), (b'0', &edits(2))]);
        let arrival = Split::new(&input, Variant::Deltas);
        let ordered = Split::new(&input, Variant::Lz);
        let order = arrival.store.order(&arrival.streams.groups());
        assert_ne!(order, (0..arrival.store.len()).collect::<Vec<usize>>());
        assert_eq!(ordered.store, arrival.store.reordered(&order).0);
        let lz = pack(&input, &[], Variant::Lz, LEVEL).unwrap();
        let coding = Coding::zstd(LEVEL);
        let deltas = encode(&ordered, &[], Variant::Deltas, coding, &mut Timer::off()).unwrap();
        assert!(
            lz.bytes.len()
                <= deltas
                    .bytes
                    .len()
                    .saturating_sub(MAGIC_DELTAS.len())
                    .saturating_add(MAGIC_LZ.len())
        );
        assert_eq!(unpack(&lz.bytes, &[], Variant::Lz).unwrap(), input);
        assert!(unpack(&lz.bytes, &[], Variant::Deltas).is_err());
    }

    /// The zstd level changes the packed bytes only: a lower level packs the same frames larger
    /// (on these inputs; with [`Variant::Lz`] LZMA2 or brotli may win every frame), and
    /// unpacking gives the input back without knowing the level, with and without a dictionary.
    #[test]
    fn the_level_is_a_choice_of_packing_only() {
        let samples: Vec<Vec<u8>> = (0..40).map(log).collect();
        let input = tar(&[(b'0', &edits(1)), (b'0', &log(5)), (b'0', &edits(2))]);
        for variant in [Variant::Whole, Variant::Lines, Variant::Deltas, Variant::Lz] {
            let trained = train(&samples, variant);
            for dict in [&[][..], &trained] {
                let sizes: Vec<usize> = [1, 3, 9, LEVEL]
                    .into_iter()
                    .map(|level| {
                        let packed = pack(&input, dict, variant, level).unwrap();
                        assert_eq!(unpack(&packed.bytes, dict, variant).unwrap(), input);
                        packed.bytes.len()
                    })
                    .collect();
                assert!(sizes.first() >= sizes.last(), "{variant:?} {sizes:?}");
                if variant != Variant::Lz {
                    assert!(sizes.first() > sizes.last(), "{variant:?} {sizes:?}");
                }
            }
        }
    }

    /// A frame of each method comes back; one that gives fewer or more bytes than it states is
    /// refused, and so is a frame of the store coder without one.
    #[test]
    fn frames_of_every_method_come_back() {
        let bytes = edits(3);
        let mut decompressor = zstd::bulk::Decompressor::with_dictionary(&[]).unwrap();
        let store: Option<&dyn Coder> = Some(&StandIn);
        for (kind, kept) in [
            (LZMA2, lz::lzma2(&bytes).unwrap()),
            (BROTLI, lz::brotli(&bytes).unwrap()),
            (BSC, StandIn.encode(&bytes).unwrap()),
        ] {
            for (len, back) in [
                (bytes.len(), Some(bytes.clone())),
                (bytes.len().saturating_sub(1), None),
            ] {
                let mut packed = vec![kind];
                put_len(&mut packed, len);
                put_len(&mut packed, kept.len());
                packed.extend_from_slice(&kept);
                let mut rest = packed.as_slice();
                assert_eq!(frame(&mut rest, &mut decompressor, store).unwrap(), back);
                let mut rest = packed.as_slice();
                let without = frame(&mut rest, &mut decompressor, None).unwrap();
                assert_eq!(without.is_some(), kind != BSC && back.is_some());
            }
        }
    }

    /// Prototype A keeps the long strings close to earlier ones as deltas: the text of its
    /// store is less than half of that of prototype 1, which keeps them whole, and it has
    /// copies; the other streams are the same. Whether the packed store is smaller is what
    /// `bench run` measures: on input this small, zstd finds the repeats as well.
    #[test]
    fn near_long_strings_are_kept_as_deltas() {
        let input = tar(&[(b'0', &edits(1)), (b'0', &edits(2))]);
        let whole = pack(&input, &[], Variant::Whole, LEVEL).unwrap();
        let deltas = pack(&input, &[], Variant::Deltas, LEVEL).unwrap();
        assert_eq!(unpack(&deltas.bytes, &[], Variant::Deltas).unwrap(), input);
        let split = Split::new(&input, Variant::Whole);
        let (text, _) = split.store.encode();
        let (delta_text, _, copies) = split.store.encode_deltas();
        assert!(
            delta_text.len() < text.len().div_ceil(2),
            "{} of {}",
            delta_text.len(),
            text.len()
        );
        assert_ne!(copies, Vec::<u8>::new());
        let (mut same_whole, mut same_deltas) = (whole.streams, deltas.streams);
        same_whole.store = 0;
        same_deltas.store = 0;
        assert_eq!(same_whole, same_deltas);
        // Each prototype refuses what the other packed.
        assert!(unpack(&deltas.bytes, &[], Variant::Whole).is_err());
        assert!(unpack(&whole.bytes, &[], Variant::Deltas).is_err());
        assert!(unpack(&whole.bytes, &[], Variant::Lz).is_err());
    }

    /// With [`Variant::Lines`] the store keeps the file read with line numbers as the same
    /// text as the file read without, and a stream of its own describes the numbers, counted
    /// as line numbers; the other streams are those of prototype 1. Unpacking finds the variant
    /// by the magic, and no other variant reads the packed file.
    #[test]
    fn line_numbers_are_taken_out_of_the_store_into_a_stream_of_their_own() {
        let input = tar(&[(b'0', &views(1)), (b'0', &views(2))]);
        let whole = pack(&input, &[], Variant::Whole, LEVEL).unwrap();
        let lines = pack(&input, &[], Variant::Lines, LEVEL).unwrap();
        assert_eq!(unpack(&lines.bytes, &[], Variant::Lines).unwrap(), input);
        for (packed, variant) in [(&whole, Variant::Whole), (&lines, Variant::Lines)] {
            assert_eq!(Variant::of_prototype_1(&packed.bytes), variant);
        }
        let split = Split::new(&input, Variant::Lines);
        let (text, _) = split.store.encode();
        let (lines_text, _, described) = split.store.encode_lines();
        let entries = text.split(|&byte| byte == b'\n').collect::<Vec<_>>();
        let stripped = lines_text.split(|&byte| byte == b'\n').collect::<Vec<_>>();
        // Per file: three views with their numbers out are the plain file; grep -n stays.
        for file in [0, 5] {
            assert_ne!(entries[file], entries[file.saturating_add(4)]);
            for view in file..file.saturating_add(3) {
                assert_eq!(stripped[view], stripped[file.saturating_add(4)], "{view}");
            }
            let grep = file.saturating_add(3);
            assert_eq!(stripped[grep], entries[grep]);
        }
        // Each entry has a description, one byte 0 for those without numbers.
        assert_eq!(described.first(), Some(&1));
        assert!(lines.streams.line_numbers > 0 && whole.streams.line_numbers == 0);
        let (mut same_whole, mut same_lines) = (whole.streams, lines.streams);
        (same_whole.store, same_lines.store, same_lines.line_numbers) = (0, 0, 0);
        assert_eq!(same_whole, same_lines);
        for variant in [Variant::Whole, Variant::Deltas, Variant::Lz] {
            assert!(unpack(&lines.bytes, &[], variant).is_err(), "{variant:?}");
        }
        assert!(unpack(&whole.bytes, &[], Variant::Lines).is_err());
    }

    /// The kind bytes of the frames of `packed`, after the magic of `variant`.
    fn kinds(packed: &[u8], variant: Variant) -> Vec<u8> {
        let mut rest = packed.strip_prefix(variant.magic()).unwrap();
        let mut kinds = Vec::new();
        while let Some((kind, _, _)) = raw_frame(&mut rest) {
            kinds.push(kind);
        }
        kinds
    }

    /// A coder whose decode gives back what it is given, so the store does not come back.
    struct Wrong;

    impl Coder for Wrong {
        fn encode(&self, bytes: &[u8]) -> io::Result<Vec<u8>> {
            StandIn.encode(bytes)
        }

        fn decode(&self, coded: &[u8]) -> io::Result<Vec<u8>> {
            Ok(coded.to_vec())
        }
    }

    /// A coder that codes but fails to decode, as a tool that breaks on the way back.
    struct Failing;

    impl Coder for Failing {
        fn encode(&self, bytes: &[u8]) -> io::Result<Vec<u8>> {
            StandIn.encode(bytes)
        }

        fn decode(&self, _coded: &[u8]) -> io::Result<Vec<u8>> {
            Err(io::Error::other("the stand-in fails"))
        }
    }

    /// With [`Variant::WholeBsc`] and [`Variant::LinesBsc`] the text of the store is coded by
    /// the store coder in place of zstd, in a frame of [`BSC`]; every other stream is the same
    /// as without. Unpacking finds the variant by the magic and needs the coder; no other
    /// variant reads the packed file. An error of the coder on the way back is the error of
    /// packing, and a coder that does not give the store back fails it as any split would.
    #[test]
    fn the_store_is_coded_by_the_store_coder_in_place_of_zstd() {
        let input = tar(&[(b'0', &views(1)), (b'0', &log(2))]);
        let coding = Coding {
            level: Some(9),
            store: &StandIn,
        };
        let off = &mut Timer::off();
        for (zstd, bsc) in [
            (Variant::Whole, Variant::WholeBsc),
            (Variant::Lines, Variant::LinesBsc),
        ] {
            let plain = pack(&input, &[], zstd, 9).unwrap();
            let coded = pack_timed(&input, &[], bsc, coding, off).unwrap();
            assert_eq!(Variant::of_prototype_1(&coded.bytes), bsc);
            let back = unpack_timed(&coded.bytes, &[], bsc, &StandIn, off).unwrap();
            assert_eq!(back, input);
            // The index, the tar frame, then the text of the store.
            assert_eq!(kinds(&plain.bytes, zstd)[2], ZSTD);
            assert_eq!(kinds(&coded.bytes, bsc)[2], BSC);
            // The same streams but the store; the index differs by the magic only.
            let (mut same_plain, mut same_coded) = (plain.streams, coded.streams);
            for (streams, variant) in [(&mut same_plain, zstd), (&mut same_coded, bsc)] {
                streams.store = 0;
                let magic = u64::try_from(variant.magic().len()).unwrap();
                streams.index = streams.index.saturating_sub(magic);
            }
            assert_eq!(same_plain, same_coded);
            for other in [Variant::Whole, Variant::Lines, Variant::Deltas, Variant::Lz] {
                let refused = unpack_timed(&coded.bytes, &[], other, &StandIn, off);
                assert!(refused.is_err(), "{other:?}");
            }
            fails_without_a_working_coder(&input, &coded.bytes, bsc);
        }
    }

    /// `variant` packs `input` and unpacks `coded` only with a coder that works: without one,
    /// with one that fails on the way back and with one that does not give the store back.
    fn fails_without_a_working_coder(input: &[u8], coded: &[u8], variant: Variant) {
        for err in [
            pack(input, &[], variant, 9).unwrap_err(),
            unpack(coded, &[], variant).unwrap_err(),
        ] {
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
            assert_eq!(err.to_string(), no_coder().to_string());
        }
        let off = &mut Timer::off();
        let failing = Coding {
            level: None,
            store: &Failing,
        };
        let err = pack_timed(input, &[], variant, failing, off).unwrap_err();
        assert_eq!(err.to_string(), "the stand-in fails");
        let wrong = Coding {
            level: None,
            store: &Wrong,
        };
        let err = pack_timed(input, &[], variant, wrong, off).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(unpack_timed(coded, &[], variant, &Wrong, off).is_err());
    }

    #[test]
    fn files_and_tar_archives_come_back_byte_for_byte() {
        let (a, b) = (log(1), log(2));
        let unterminated = b"{\"x\":1}\n{\"y\":2}";
        for input in [&a[..], b"", b"\n", b"x", unterminated] {
            let packed = round_trip(input, &[]);
            assert_eq!(shape(&packed, &[]), FILE, "{input:?}");
        }
        let archive = tar(&[
            (b'0', &a),
            (b'5', b""),
            (b'L', b"a long name"),
            (0, &b),
            (b'0', unterminated),
            (b'0', b""),
        ]);
        let packed = round_trip(&archive, &[]);
        assert_eq!(shape(&packed, &[]), TAR);
        assert!(
            packed.len() < archive.len().div_euclid(4),
            "{} of {}",
            packed.len(),
            archive.len()
        );
        // The second file adds little: its long strings are stored already.
        let alone = round_trip(&tar(&[(b'0', &a)]), &[]);
        assert!(packed.len() < alone.len().saturating_mul(3).div_euclid(2));
    }

    #[test]
    fn what_is_no_tar_this_prototype_reads_is_one_file() {
        let a = log(1);
        let mut short = tar(&[(b'0', &a)]);
        short.truncate(600);
        let mut size_in_spaces = tar(&[(b'0', &a)]);
        put(&mut size_in_spaces, 124, b"            ");
        let mut base_256 = tar(&[(b'0', &a)]);
        put(&mut base_256, 124, b"\x80");
        let mut size_text = tar(&[(b'0', &a)]);
        put(&mut size_text, 124, b"  \xff");
        for input in [short, size_in_spaces, base_256, size_text] {
            let packed = round_trip(&input, &[]);
            assert_eq!(shape(&packed, &[]), FILE);
        }
        let mut spaced = tar(&[(b'0', &a)]);
        put(&mut spaced, 124, format!("  {:o} ", a.len()).as_bytes());
        assert_eq!(shape(&round_trip(&spaced, &[]), &[]), TAR);
    }

    #[test]
    fn an_input_that_would_not_come_back_is_an_error() {
        let input = log(3);
        let wrong = pack(b"other", &[], Variant::Whole, LEVEL).unwrap();
        let err = checked(&input, wrong, &[], Variant::Whole, &NoCoder).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            err.to_string(),
            "the split did not give the input back byte for byte"
        );
    }

    #[test]
    fn a_dictionary_trained_on_samples_packs_smaller() {
        let samples: Vec<Vec<u8>> = (0..40).map(log).collect();
        let dict = train(&samples, Variant::Whole);
        assert!(!dict.is_empty() && dict.len() <= DICT_BYTES);
        let input = log(99);
        let plain = round_trip(&input, &[]);
        let with = round_trip(&input, &dict);
        assert!(with.len() < plain.len(), "{} < {}", with.len(), plain.len());
        assert!(unpack(&with, &[], Variant::Whole).is_err());
        assert_eq!(train(&[b"{}".to_vec()], Variant::Whole), Vec::<u8>::new());
    }

    #[test]
    fn broken_packed_files_are_refused() {
        let input = tar(&[(b'0', &log(4))]);
        let packed = pack(&input, &[], Variant::Whole, LEVEL).unwrap().bytes;
        // The index is stored as it is, the tar frame compressed.
        let zstd_at = INDEX.saturating_add(usize::from(packed[MAGIC.len()..][2]));
        assert_eq!((packed[MAGIC.len()], packed[zstd_at]), (STORED, ZSTD));
        let mut wrong_shape = packed.clone();
        wrong_shape[INDEX] = 7;
        let mut wrong_kind = packed.clone();
        wrong_kind[MAGIC.len()] = 9;
        let mut stored_short = packed.clone();
        stored_short[MAGIC.len()..][1] = stored_short[MAGIC.len()..][1].wrapping_add(1);
        let mut zstd_long = packed.clone();
        zstd_long[zstd_at..][1] = zstd_long[zstd_at..][1].wrapping_sub(1);
        let mut zstd_short = packed.clone();
        zstd_short[zstd_at..][1] = zstd_short[zstd_at..][1].wrapping_add(1);
        let mut extra_frame = packed.clone();
        extra_frame.extend_from_slice(&[STORED, 0, 0]);
        let mut huge = MAGIC.to_vec();
        huge.push(ZSTD);
        put_len(&mut huge, usize::MAX);
        put_len(&mut huge, 1);
        huge.push(0);
        let broken: [&[u8]; 11] = [
            b"",
            b"agentar-proto-1\n",
            packed.split_last().unwrap().1,
            &packed[..INDEX.saturating_sub(1)],
            &wrong_shape,
            &wrong_kind,
            &stored_short,
            &zstd_long,
            &zstd_short,
            &extra_frame,
            &huge,
        ];
        for (index, bytes) in broken.into_iter().enumerate() {
            assert!(unpack(bytes, &[], Variant::Whole).is_err(), "{index}");
        }
    }

    /// The packed bytes of `split`, untimed.
    fn encoded(split: &Split, variant: Variant) -> Vec<u8> {
        encode(split, &[], variant, Coding::zstd(LEVEL), &mut Timer::off())
            .unwrap()
            .bytes
    }

    /// The input from `frames`, untimed.
    fn joined(frames: Vec<Vec<u8>>, variant: Variant) -> Option<Vec<u8>> {
        join(frames, variant, &mut Timer::off())
    }

    #[test]
    fn frames_that_do_not_fit_together_are_refused() {
        let file = b"{\"a\":1}\n".to_vec();
        let split = Split::new(&file, Variant::Whole);
        let mut members = Split::new(&file, Variant::Whole);
        members.members.push((1, false));
        let mut lines = Split::new(&file, Variant::Whole);
        lines.members[0].0 = 2;
        let mut names = Split::new(&file, Variant::Whole);
        names.shape = TAR;
        let tar_split = Split::new(&tar(&[(b'0', &file), (b'0', &file)]), Variant::Whole);
        let mut fewer = Split::new(&tar(&[(b'0', &file)]), Variant::Whole);
        fewer.members.push((0, false));
        let mut longer = Split::new(&tar(&[(b'0', &file)]), Variant::Whole);
        longer.members[0].0 = 0;
        for (index, split) in [members, lines, names, fewer, longer].iter().enumerate() {
            let packed = encoded(split, Variant::Whole);
            assert!(unpack(&packed, &[], Variant::Whole).is_err(), "{index}");
        }
        for variant in [Variant::Whole, Variant::Deltas, Variant::Lz] {
            assert!(unpack(&encoded(&split, variant), &[], variant).is_ok());
            assert!(unpack(&encoded(&tar_split, variant), &[], variant).is_ok());
        }
        let mut frames = vec![Vec::new(); 4];
        frames[0] = vec![FILE, 0, 1, 1, b'x'];
        assert_eq!(joined(frames, Variant::Whole), None);
        // One empty file and no stream; the index must end there and no frame may follow.
        let empty = vec![vec![FILE, 1, 0, 0, 0], Vec::new(), Vec::new(), Vec::new()];
        assert_eq!(joined(empty.clone(), Variant::Whole), Some(Vec::new()));
        // With deltas the store has a third frame, the copies.
        assert_eq!(joined(empty.clone(), Variant::Deltas), None);
        let mut copies = empty.clone();
        copies.insert(4, Vec::new());
        assert_eq!(joined(copies, Variant::Deltas), Some(Vec::new()));
        let mut longer_index = empty.clone();
        longer_index[0].push(0);
        assert_eq!(joined(longer_index, Variant::Whole), None);
        let mut more = empty;
        more.push(Vec::new());
        assert_eq!(joined(more, Variant::Whole), None);
        assert_eq!(tar_join(&[0; BLOCK], vec![b"x".to_vec()]), None);
        let mut cut_frame = tar(&[(b'5', b"")]);
        cut_frame.truncate(600);
        put(&mut cut_frame, 124, b"00000000777\0");
        assert_eq!(tar_join(&cut_frame, Vec::new()), None);
    }

    /// A line of JSON whose string holds a file view: `count` lines numbered from `first`,
    /// right-aligned to `width` (0 for no padding) and ended by `separator`, each with `text`.
    fn numbered(first: usize, count: usize, width: usize, separator: &str, text: &str) -> String {
        let lines: Vec<String> = (first..first.saturating_add(count))
            .map(|number| format!("{number:>width$}{separator}{text}\\n"))
            .collect();
        format!("{{\"o\":\"{}\"}}\n", lines.concat())
    }

    /// A piece of an invented file: a character of JSON or text, a JSON escape, or a whole line
    /// of JSON holding a file view in one of the forms of ADR 0041.
    fn piece() -> impl Strategy<Value = String> {
        let view = (
            0_usize..120,
            0_usize..8,
            prop::sample::select(vec![0_usize, 1, 6]),
            prop::sample::select(vec!["\\t", "\u{2192}", "\\u2192"]),
            prop::sample::select(vec!["", "let value = compute(1);", "fn main() {}"]),
        )
            .prop_map(|(first, count, width, separator, text)| {
                numbered(first, count, width, separator, text)
            });
        prop_oneof![
            4 => prop::sample::select(vec!["{", "}", "\"", "\n", ":", ",", "a", "1", "\0", "\\n", "\\t", " "])
                .prop_map(str::to_owned),
            1 => view,
        ]
    }

    proptest! {
        #[test]
        fn any_files_in_a_tar_come_back(
            files in prop::collection::vec(
                prop::collection::vec(piece(), 0..40).prop_map(|pieces| pieces.concat().into_bytes()),
                0..4,
            ),
            level in 1..=19_i32,
        ) {
            let entries: Vec<(u8, &[u8])> = files.iter().map(|file| (b'0', file.as_slice())).collect();
            let archive = tar(&entries);
            let coding = Coding { level: Some(level), store: &StandIn };
            let off = &mut Timer::off();
            for variant in [Variant::Whole, Variant::Deltas, Variant::Lz, Variant::Lines, Variant::WholeBsc, Variant::LinesBsc] {
                for input in files.iter().chain([&archive]) {
                    let packed = pack_timed(input, &[], variant, coding, off).unwrap();
                    prop_assert_eq!(&unpack_timed(&packed.bytes, &[], variant, &StandIn, off).unwrap(), input);
                }
            }
        }
    }
}
