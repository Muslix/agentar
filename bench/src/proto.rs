//! `bench proto`: the field-stream prototype. Splits every line of JSON into its skeleton and
//! one stream of values per field path, builds every file again from the streams alone and
//! checks it against the BLAKE3 of the original. A line that is not JSON, or that would not
//! come back byte for byte, is stored unchanged and counted as fallback. Long strings are
//! stored once per source, shared by its lines and files; the value streams refer to them.
//! UUIDs become 16 bytes and timestamps of RFC 3339 the difference to the one before in their
//! path, each only when its code gives it back as written.
//!
//! `bench proto pack`, `unpack` and `train` run one prototype through the interface of
//! [`prototype`], for `bench run`. `bench proto bits` measures the coder of prototype B on the
//! streams of prototype 1 ([`bits`]). `bench proto images` writes the images the base64 block
//! stores as bytes, so tools that repack images can be measured on them. With
//! `--store-coder bsc`, prototype 1 codes its store with the external tool bsc ([`bsc`]).
//! `bench proto append` and `unpack-archive` keep files as an archive of prototype 1 that
//! grows one segment per file ([`segment`]), in a directory; `bench proto fetch` reads one file
//! of it back without the segments it does not need, and `bench proto search` counts the lines
//! with a fixed text in a string value without rebuilding them ([`search`]).

mod base64;
mod bits;
mod bsc;
mod bytes;
mod cm;
mod codes;
mod delta;
mod json;
mod lz;
mod mixing;
mod pack;
mod prototype;
mod render;
mod search;
mod segment;
mod store;
mod streams;
mod timestamp;
mod timings;
mod uuid;
mod views;

use std::collections::HashSet;
use std::fs;
use std::hint::black_box;
use std::io::{self, Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};

use bsc::Bsc;
use pack::Coding;
pub use prototype::{KINDS, StreamBytes};
use prototype::{Name, StoreCoder, Transform};
use store::Store;
pub use streams::Counts;
use streams::Streams;
use timings::{Clock, Timer};

use crate::images::Format;
use crate::sources::{self, in_source};
use crate::{run, table};

/// Arguments of `bench proto`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub struct Args {
    #[command(subcommand)]
    step: Option<Step>,
    /// Directory of logs, one subdirectory per source
    #[arg(required = true)]
    dir: Option<PathBuf>,
    /// Print JSON instead of a Markdown table
    #[arg(long)]
    json: bool,
}

/// The prototypes as packers, for `bench run` (bench/tools.json).
#[derive(Debug, Clone, PartialEq, Eq, clap::Subcommand)]
enum Step {
    /// Pack one file or a tar archive with a prototype
    ///
    /// The members of a tar archive are split as one text, so value streams and long strings
    /// cover every file; tar headers and padding stay as they are. Packing unpacks again and
    /// compares; if the input does not come back byte for byte, packing fails. Not the archive
    /// format of agentar.
    Pack(Pack),
    /// Unpack what `bench proto pack` packed, with the same prototype and dictionary
    Unpack(Unpack),
    /// Train a dictionary on the streams of sample files
    ///
    /// Every file in SAMPLES is split as `bench proto pack` splits its input. Writes an empty
    /// dictionary when the samples are too few or too small for one.
    Train(Train),
    /// Bits per byte of every kind of stream: the context-mixing coder against zstd -19
    ///
    /// Splits one file or a tar archive as `bench proto pack --prototype fields-zstd` does and
    /// codes its streams twice, without framing: with the coder of prototype B, the streams of
    /// a kind one after the other through one model, and with zstd -19, each stream on its own
    /// as fields-zstd compresses it. Prints a Markdown table, numbers only. Fails when the
    /// coder does not give a stream back byte for byte.
    Bits(Bits),
    /// Write every image of one format that the base64 block stores as bytes, once each
    ///
    /// Splits every file in DIR as `bench proto` does and writes each distinct image of FORMAT
    /// that the base64 block decodes (ADR 0037), byte for byte as it was encoded, to
    /// OUT/<BLAKE3>.<FORMAT>. OUT must not exist yet. The images are content of the logs: keep
    /// OUT under testdata/, which git ignores. Prints the number of images and their bytes.
    Images(Images),
    /// Append files to an archive of prototype 1, one segment per file
    ///
    /// Each FILE, named by its path as given (relative, without ..), becomes the next segment
    /// of ARCHIVE, a directory created when missing: its streams packed on their own with zstd
    /// (level 19 unless --level says), and the long strings no earlier segment holds; a long
    /// string an earlier segment holds is only referred to. Reads the store of the segments
    /// ARCHIVE has first, so files appended in one call or in several give the same segments.
    /// Unpacks every new segment again and fails if its file does not come back byte for byte.
    /// Prints the number of segments and the bytes of the archive. Not the archive format of
    /// agentar.
    Append(Append),
    /// Unpack every file of an archive that `bench proto append` wrote
    ///
    /// Writes each file under OUT by the name it was appended with, checking its BLAKE3; never
    /// overwrites a file.
    UnpackArchive(UnpackArchive),
    /// Fetch one file of an archive that `bench proto append` wrote, without unpacking the rest
    ///
    /// Reads the head of each segment up to the one of PATH, the name the file was appended
    /// with, then that segment, and of the earlier segments only the store frames of those
    /// that hold a long string the file refers to. Writes the file to OUT, a new file, checking
    /// its BLAKE3. Prints the segments whose head it read, the segments it read more of, the
    /// bytes it read, the bytes of the archive and the share it read; with --read, also writes
    /// the bytes it read to a file, for `bench run`.
    Fetch(Fetch),
    /// Count the lines of an archive that `bench proto append` wrote with TEXT in a string value
    ///
    /// A line counts when one of its string values holds TEXT between its quotes, its bytes as
    /// written (escapes are not decoded); keys, numbers and literals do not count, nor does
    /// TEXT across the end of a value. A line kept unchanged (not JSON) counts when it holds
    /// TEXT anywhere. Reads every segment, searches each long string of the store once, where
    /// it comes in, and the other values in their streams, without rebuilding a line. Prints
    /// the segments, the lines, the long strings searched and the lines with TEXT; with
    /// --count, also writes the lines with TEXT to a file, for `bench run`.
    Search(Search),
}

/// The arguments of `append`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Append {
    /// The prototype: only fields-zstd appends
    #[arg(long, value_enum)]
    prototype: Name,
    /// The zstd level of every zstd frame of the new segments, 1 to 19 [default: 19]; unpack,
    /// fetch and search need no level
    #[arg(long, value_parser = clap::value_parser!(i32).range(1..=19))]
    level: Option<i32>,
    /// Directory of the archive, one file per segment
    archive: PathBuf,
    /// Files to append, in this order
    #[arg(required = true)]
    files: Vec<PathBuf>,
}

/// The arguments of `fetch`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Fetch {
    /// Write the bytes read to FILE, as a number
    #[arg(long, value_name = "FILE")]
    read: Option<PathBuf>,
    /// Directory of the archive
    archive: PathBuf,
    /// The name of the file in the archive, as it was appended
    path: String,
    /// The file to write it to; must not exist yet
    out: PathBuf,
}

/// The arguments of `search`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Search {
    /// Write the number of lines with the text to FILE
    #[arg(long, value_name = "FILE")]
    count: Option<PathBuf>,
    /// Directory of the archive
    archive: PathBuf,
    /// The text to search for, as bytes
    text: String,
}

/// The arguments of `unpack-archive`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct UnpackArchive {
    /// Directory of the archive
    archive: PathBuf,
    /// Directory to write the files to
    out: PathBuf,
}

/// The arguments of `pack`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Pack {
    #[command(flatten)]
    files: Files,
    /// The zstd level of every zstd frame, 1 to 19 [default: 19]; unpack needs no level, and
    /// fields-cm, which has no zstd frames, refuses one
    #[arg(long, value_parser = clap::value_parser!(i32).range(1..=19))]
    level: Option<i32>,
    /// A transform of the long strings before packing, fields-zstd only: line-numbers takes the
    /// line numbers of file views out (ADR 0041). Unpack needs no option: the packed file says
    #[arg(long, value_enum)]
    transforms: Option<Transform>,
    /// The coder of the store of long strings in place of zstd, fields-zstd only: bsc runs the
    /// tool bsc, as the benchmark image has it, as `bsc e … -b1024 -e2` (ADR 0042). Unpack
    /// needs no option, but runs `bsc d` for such a file
    #[arg(long, value_enum)]
    store_coder: Option<StoreCoder>,
    /// Write the packed bytes per kind of stream to FILE, as JSON
    #[arg(long, value_name = "FILE")]
    streams: Option<PathBuf>,
    /// Write the time of each step to FILE, as JSON, creating its directory: read, split, codes,
    /// store, checksum, base64, compress, check (unpack again and compare), write; fields-zstd
    /// only
    #[arg(long, value_name = "FILE")]
    timings: Option<PathBuf>,
}

/// The arguments of `unpack`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Unpack {
    #[command(flatten)]
    files: Files,
    /// Write the time of each step to FILE, as JSON, creating its directory: read, decompress,
    /// base64, store, join, codes, checksum (BLAKE3 over the unpacked file, which fields-zstd
    /// keeps none of), write; fields-zstd only
    #[arg(long, value_name = "FILE")]
    timings: Option<PathBuf>,
}

/// The prototype and files of `pack` and `unpack`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Files {
    /// The prototype
    #[arg(long, value_enum)]
    prototype: Name,
    /// Dictionary written by `bench proto train`
    #[arg(long, value_name = "FILE")]
    dict: Option<PathBuf>,
    /// File to read
    input: PathBuf,
    /// File to write
    output: PathBuf,
}

/// The input of `bits`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Bits {
    /// File to read
    input: PathBuf,
}

/// The arguments of `images`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Images {
    /// The image format to write
    #[arg(long, value_enum)]
    format: Format,
    /// Directory of logs, one subdirectory per source
    dir: PathBuf,
    /// Directory to create and write the images to
    out: PathBuf,
}

/// The prototype and paths of `train`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Train {
    /// The prototype
    #[arg(long, value_enum)]
    prototype: Name,
    /// The transform that pack will take, so the dictionary learns the streams it packs;
    /// fields-zstd only, as for pack
    #[arg(long, value_enum)]
    transforms: Option<Transform>,
    /// Directory of sample files
    samples: PathBuf,
    /// Dictionary to write
    dict: PathBuf,
}

/// Runs a step of the packer, or splits and rebuilds every file in the directory and returns
/// the table or the JSON to print. Fails when a file cannot be read or does not come back byte
/// for byte.
pub fn run(args: &Args) -> io::Result<String> {
    if let Some(step) = &args.step {
        return run_step(step);
    }
    let dir = args.dir.clone().unwrap_or_default();
    let sources = count(&dir)
        .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", dir.display())))?;
    let total = sum(&sources);
    check(&total)?;
    Ok(if args.json {
        render::json(&sources, &total)?
    } else {
        render::table(&sources, &total)
    })
}

/// The numbers of the prototype over every source in `dir`, for `bench run`.
pub fn totals(dir: &Path) -> io::Result<Counts> {
    count(dir).map(|sources| sum(&sources))
}

/// The sum of the numbers of every source.
fn sum(sources: &[(String, Counts)]) -> Counts {
    let mut total = Counts::default();
    for (_, counts) in sources {
        total.add(counts);
    }
    total
}

/// Packs, unpacks or trains, reading and writing the files the step names, or measures the
/// file it names and returns the table to print.
fn run_step(step: &Step) -> io::Result<String> {
    match step {
        Step::Bits(Bits { input }) => {
            return Ok(bits::table(&bits::bits(&fs::read(input)?)?));
        }
        Step::Images(images) => return write_images(images),
        Step::Append(append) => return append_files(append),
        Step::UnpackArchive(archive) => unpack_archive(archive),
        Step::Fetch(fetch) => return fetch_file(fetch),
        Step::Search(search) => return search_archive(search),
        Step::Pack(pack) => pack_file(pack),
        Step::Unpack(unpack) => unpack_file(unpack),
        Step::Train(train) => train_dict(train),
    }?;
    Ok(String::new())
}

/// Packs the input of `pack` into its output, and writes the packed bytes per kind of stream
/// and the time of each step where it says.
fn pack_file(
    Pack {
        files,
        level,
        transforms,
        store_coder,
        streams,
        timings,
    }: &Pack,
) -> io::Result<()> {
    let prototype = files.prototype.with(*transforms, *store_coder)?;
    let stopwatch = timings.is_some().then(run::stopwatch);
    let mut timer = timer(
        files.prototype,
        stopwatch.as_ref().map(|clock| clock as Clock),
    )?;
    let (input, dict) = (fs::read(&files.input)?, dict(files)?);
    timer.lap(timings::Step::Read);
    let bsc = Bsc::next_to(&files.output);
    let coding = Coding {
        level: *level,
        store: &bsc,
    };
    let packed = prototype.pack(&input, &dict, coding, &mut timer)?;
    let counted = serde_json::to_string(&packed.streams)?;
    streams
        .as_ref()
        .map_or(Ok(()), |path| fs::write(path, counted))?;
    fs::write(&files.output, packed.bytes)?;
    timer.lap(timings::Step::Write);
    write_timings(timings.as_deref(), &timer, &timings::PACK)
}

/// Unpacks the input of `unpack` into its output, a store coded by bsc with bsc, and writes the
/// time of each step where it says. Timing also takes the BLAKE3 of the unpacked file, the
/// check an archive with a checksum per file would make.
fn unpack_file(Unpack { files, timings }: &Unpack) -> io::Result<()> {
    let stopwatch = timings.is_some().then(run::stopwatch);
    let mut timer = timer(
        files.prototype,
        stopwatch.as_ref().map(|clock| clock as Clock),
    )?;
    let (input, dict) = (fs::read(&files.input)?, dict(files)?);
    timer.lap(timings::Step::Read);
    let prototype = files.prototype.prototype();
    let unpacked = prototype.unpack(&input, &dict, &Bsc::next_to(&files.output), &mut timer)?;
    if timings.is_some() {
        black_box(blake3::hash(black_box(&unpacked)));
        timer.lap(timings::Step::Checksum);
    }
    fs::write(&files.output, unpacked)?;
    timer.lap(timings::Step::Write);
    write_timings(timings.as_deref(), &timer, &timings::UNPACK)
}

/// A timer on `clock`, or one that times nothing and reads no clock when there is none (no
/// `--timings`). An error when there is one for another prototype than prototype 1, the only
/// one that times its steps.
fn timer(prototype: Name, clock: Option<Clock<'_>>) -> io::Result<Timer<'_>> {
    match clock {
        None => Ok(Timer::off()),
        Some(clock) if prototype == Name::Zstd => Ok(Timer::on(clock)),
        Some(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "only prototype 1 (fields-zstd) times its steps",
        )),
    }
}

/// Writes the time of each of `steps` to `path`, as one line of JSON, if there is one, and
/// creates its directory first, so a list of `bench run` can start the command with
/// `bench proto` and still be counted as a prototype.
fn write_timings(path: Option<&Path>, timer: &Timer, steps: &[timings::Step]) -> io::Result<()> {
    path.map_or(Ok(()), |path| {
        let json = serde_json::to_string(&timer.timings(steps))?;
        path.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::write(path, format!("{json}\n"))
    })
}

/// Writes every distinct image of the chosen format in the stores of the sources of `dir` to
/// a new directory and returns the table to print: their number and bytes.
fn write_images(Images { format, dir, out }: &Images) -> io::Result<String> {
    fs::create_dir(out)?;
    let extension = format!("{format:?}").to_lowercase();
    let mut written = HashSet::new();
    let mut bytes = 0_u64;
    for source in sources::list(dir)? {
        let mut store = Store::default();
        for path in &source.files {
            let file = in_source(&source.name, fs::read(path))?;
            Streams::split(&file, &mut store);
        }
        for image in store.images(*format) {
            let hash = blake3::hash(&image);
            if written.insert(hash) {
                fs::write(out.join(format!("{hash}.{extension}")), &image)?;
                bytes = bytes.saturating_add(u64::try_from(image.len()).unwrap_or(u64::MAX));
            }
        }
    }
    Ok(format!(
        "| format | images | bytes |\n| :--- | ---: | ---: |\n| {extension} | {} | {bytes} |\n",
        written.len()
    ))
}

/// The path of segment `number` of `archive`: the number in eight digits, so that the
/// segments sort by name in their order.
fn segment_path(archive: &Path, number: usize) -> PathBuf {
    archive.join(format!("{number:08}.seg"))
}

/// Segment `number` of `archive`, `None` when it has none of that number.
fn read_segment(archive: &Path, number: usize) -> io::Result<Option<Vec<u8>>> {
    match fs::read(segment_path(archive, number)) {
        Ok(segment) => Ok(Some(segment)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Writes `bytes` to a new file at `path`; an error when there is one already.
fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::File::create_new(path)?.write_all(bytes)
}

/// An error of a file that cannot be appended, with its path.
fn refused(path: &Path, why: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{}: {why}", path.display()),
    )
}

/// Appends the files of `append` to its archive, one segment each, after reading the store
/// of the segments it has, and returns the table to print: the segments of the archive and
/// their bytes.
fn append_files(
    Append {
        prototype,
        level,
        archive,
        files,
    }: &Append,
) -> io::Result<String> {
    if *prototype != Name::Zstd {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "only prototype 1 (fields-zstd) appends to an archive",
        ));
    }
    fs::create_dir_all(archive)?;
    let mut store = Store::default();
    let mut names = HashSet::new();
    let (mut segments, mut bytes) = (0_usize, 0_usize);
    while let Some(segment) = read_segment(archive, segments)? {
        names.insert(segment::load(&segment, &mut store)?);
        (segments, bytes) = (
            segments.saturating_add(1),
            bytes.saturating_add(segment.len()),
        );
    }
    for path in files {
        let name = path.to_str().ok_or_else(|| refused(path, "not UTF-8"))?;
        if !segment::relative(name) {
            return Err(refused(
                path,
                "a file to append needs a relative path without ..",
            ));
        }
        if !names.insert(name.to_owned()) {
            return Err(refused(path, "the archive holds a file of this name"));
        }
        let file = fs::read(path)?;
        let segment = segment::append(name, &file, &mut store, level.unwrap_or(pack::LEVEL))?;
        write_new(&segment_path(archive, segments), &segment)?;
        (segments, bytes) = (
            segments.saturating_add(1),
            bytes.saturating_add(segment.len()),
        );
    }
    Ok(format!(
        "| segments | bytes |\n| ---: | ---: |\n| {segments} | {bytes} |\n"
    ))
}

/// Writes every file of the archive that `archive` names under its output directory, by the
/// name it was appended with; an error when the archive has no segment.
fn unpack_archive(UnpackArchive { archive, out }: &UnpackArchive) -> io::Result<()> {
    let mut store = Store::default();
    let mut number = 0_usize;
    while let Some(bytes) = read_segment(archive, number)? {
        let (name, file) = segment::read(&bytes, &mut store)?;
        let path = out.join(name);
        path.parent().map_or(Ok(()), fs::create_dir_all)?;
        write_new(&path, &file)?;
        number = number.saturating_add(1);
    }
    if number == 0 {
        return Err(no_segment(archive));
    }
    Ok(())
}

/// The error of an archive without a segment.
fn no_segment(archive: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!("{}: no segment 00000000.seg", archive.display()),
    )
}

/// Counts the lines of the archive that `search` names with its text in a string value,
/// segment by segment, without rebuilding them ([`segment::search`]); an error when the archive
/// has no segment. Returns the table to print.
fn search_archive(
    Search {
        count,
        archive,
        text,
    }: &Search,
) -> io::Result<String> {
    let text = search::Text::new(text.as_bytes());
    let mut found = Vec::new();
    let (mut segments, mut lines, mut matching) = (0_usize, 0_u64, 0_u64);
    while let Some(bytes) = read_segment(archive, segments)? {
        let (file_lines, file_matching) = segment::search(&bytes, &text, &mut found)?;
        segments = segments.saturating_add(1);
        lines = lines.saturating_add(file_lines);
        matching = matching.saturating_add(file_matching);
    }
    if segments == 0 {
        return Err(no_segment(archive));
    }
    write_number(count.as_deref(), matching)?;
    Ok(format!(
        "| segments | lines | long strings | lines with the text |\n\
         | ---: | ---: | ---: | ---: |\n\
         | {segments} | {lines} | {} | {matching} |\n",
        found.len()
    ))
}

/// Reads on from `file` into `start`, the bytes of its segment read so far, until they hold its
/// magic and its first `frames` frames ([`segment::missing`]); no further, so `start` holds
/// what was read.
fn read_frames(file: &mut fs::File, start: &mut Vec<u8>, frames: usize) -> io::Result<()> {
    loop {
        let missing = segment::missing(start, frames)?;
        if missing == 0 {
            return Ok(());
        }
        let limit = u64::try_from(missing).unwrap_or(u64::MAX);
        if (&mut *file).take(limit).read_to_end(start)? < missing {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "a segment of the archive ends too early",
            ));
        }
    }
}

/// A segment read up to its head while looking for a file: its number, the bytes read and
/// the number of the first entry it adds to the store.
struct Scanned {
    number: usize,
    start: Vec<u8>,
    first: usize,
}

/// Writes the file of the archive that `fetch` names to its output, reading only what it needs:
/// the heads up to its segment, the segment, and the store frames of the earlier segments it
/// refers to. Returns the table to print.
fn fetch_file(
    Fetch {
        read: read_to,
        archive,
        path,
        out,
    }: &Fetch,
) -> io::Result<String> {
    let mut scanned = Vec::new();
    let (mut file, mut segment) = loop {
        let number = scanned.len();
        let mut file = match fs::File::open(segment_path(archive, number)) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("{}: no file {path}", archive.display()),
                ));
            }
            opened => opened?,
        };
        let mut start = Vec::new();
        read_frames(&mut file, &mut start, segment::HEAD_FRAMES)?;
        let (name, first) = segment::named(&start)?;
        if name == *path {
            break (file, start);
        }
        scanned.push(Scanned {
            number,
            start,
            first,
        });
    };
    let heads = scanned.len().saturating_add(1);
    file.read_to_end(&mut segment)?;
    let parts = segment::Parts::new(&segment)?;
    let (store, earlier) = earlier_store(archive, &mut scanned, &parts)?;
    let (_, bytes) = parts.fetch(store)?;
    write_new(out, &bytes)?;
    let read = scanned
        .iter()
        .map(|segment| segment.start.len())
        .sum::<usize>();
    let read = read.saturating_add(segment.len());
    let total = archive_bytes(archive);
    let to_u64 = |len: usize| u64::try_from(len).unwrap_or(u64::MAX);
    write_number(read_to.as_deref(), to_u64(read))?;
    Ok(format!(
        "| heads read | segments read | bytes read | archive bytes | share |\n\
         | ---: | ---: | ---: | ---: | ---: |\n\
         | {heads} | {} | {read} | {total} | {} |\n",
        earlier.saturating_add(1),
        table::percent(to_u64(read), total)
    ))
}

/// The store with the entries of the earlier segments that `parts` refers to, each under its
/// number, read on from their heads in `scanned`, and how many segments that took.
fn earlier_store(
    archive: &Path,
    scanned: &mut [Scanned],
    parts: &segment::Parts,
) -> io::Result<(Store, usize)> {
    let firsts: Vec<usize> = scanned.iter().map(|segment| segment.first).collect();
    let needed = parts.earlier(&firsts);
    let mut store = Store::default();
    for segment in scanned
        .iter_mut()
        .filter(|segment| needed.contains(&segment.number))
    {
        let mut file = fs::File::open(segment_path(archive, segment.number))?;
        file.seek(io::SeekFrom::Start(
            u64::try_from(segment.start.len()).unwrap_or(u64::MAX),
        ))?;
        read_frames(&mut file, &mut segment.start, segment::STORE_FRAMES)?;
        store.skip_to(segment.first);
        segment::load(&segment.start, &mut store)?;
    }
    Ok((store, needed.len()))
}

/// Writes `number` and a newline to `path`, if there is one.
fn write_number(path: Option<&Path>, number: u64) -> io::Result<()> {
    path.map_or(Ok(()), |path| fs::write(path, format!("{number}\n")))
}

/// The bytes of the segments of `archive`, from the sizes of their files, up to the first
/// number it has no segment of.
fn archive_bytes(archive: &Path) -> u64 {
    (0..)
        .map_while(|number| fs::metadata(segment_path(archive, number)).ok())
        .fold(0, |total, meta| total.saturating_add(meta.len()))
}

/// Trains a dictionary on the sample files of `train`, in the order of their paths.
fn train_dict(train: &Train) -> io::Result<()> {
    let prototype = train.prototype.with(train.transforms, None)?;
    let entries: io::Result<Vec<PathBuf>> = fs::read_dir(&train.samples)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect();
    let mut paths = entries?;
    paths.sort();
    let samples: Vec<Vec<u8>> = paths.iter().map(fs::read).collect::<io::Result<_>>()?;
    fs::write(&train.dict, prototype.train(&samples))
}

/// The dictionary `files` names, empty when it names none.
fn dict(files: &Files) -> io::Result<Vec<u8>> {
    files.dict.as_ref().map_or_else(|| Ok(Vec::new()), fs::read)
}

/// The counts of every source in `dir`. Each file is split and rebuilt on its own, with one
/// store of long strings for all files of its source.
fn count(dir: &Path) -> io::Result<Vec<(String, Counts)>> {
    let mut counted = Vec::new();
    for source in sources::list(dir)? {
        let mut store = Store::default();
        let mut counts = Counts::default();
        for path in &source.files {
            let file = in_source(&source.name, fs::read(path))?;
            counts.add(&Streams::split(&file, &mut store).counts(&store));
        }
        counts.add(&Counts::store(&store));
        counted.push((source.name, counts));
    }
    Ok(counted)
}

/// An error unless every file came back byte for byte.
fn check(total: &Counts) -> io::Result<()> {
    let wrong = total.files.saturating_sub(total.files_bit_exact);
    if wrong == 0 {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "{wrong} of {} files did not come back byte for byte",
            total.files
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_does_not_come_back_is_an_error() {
        let mut total = Counts {
            files: 3,
            files_bit_exact: 3,
            ..Counts::default()
        };
        assert!(check(&total).is_ok());
        total.files_bit_exact = 1;
        let err = check(&total).expect_err("two files differ");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            err.to_string(),
            "2 of 3 files did not come back byte for byte"
        );
    }
}
