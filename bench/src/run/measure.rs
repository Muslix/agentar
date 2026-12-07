//! Measuring one tool on the test set in its modes, the files as one tar archive, file by file,
//! and appended one by one to an archive, and checking every file after unpacking: byte for
//! byte, and as JSON records when the bytes differ. Works in the scratch directory.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::equal;
use super::exec::{self, Usage};
use super::render::{BitExact, Fetched, Images, Measured, Outcome, Pick, Run, ToolInfo};
use super::split::{Chunker, Split};
use super::tar;
use super::tools::{Files, Mode, Tool};
use crate::images;
use crate::proto::StreamBytes;

/// Largest training sample in bytes: training files are cut at line boundaries (zstd uses at
/// most the first 128 KiB of a sample).
const SAMPLE_BYTES: usize = 65_536;

/// A file of the test set.
#[derive(Debug)]
pub struct Input {
    /// Path below the test set directory, with `/`: its name in the tar archive.
    pub path: String,
    /// Where the file is.
    pub source: PathBuf,
    pub bytes: u64,
    pub sha256: [u8; 32],
    /// Its base64 images.
    pub images: images::Found,
    /// Its opaque base64 (`analyze::opaque`).
    pub opaque: images::Found,
}

/// The files and the scratch directory of a run.
#[derive(Debug)]
pub struct Bench<'a> {
    pub work: &'a Path,
    /// The directory the files are in under their paths.
    pub root: &'a Path,
    pub all: Vec<&'a Input>,
    pub train: Vec<&'a Input>,
    pub measure: Vec<&'a Input>,
}

impl<'a> Bench<'a> {
    /// The files of `inputs` under `root`, split by `split` (indices into `inputs`), working in
    /// `work`.
    pub fn new(work: &'a Path, root: &'a Path, inputs: &'a [Input], split: &Split) -> Self {
        let pick = |indices: &[usize]| -> Vec<&'a Input> {
            indices
                .iter()
                .filter_map(|&index| inputs.get(index))
                .collect()
        };
        Self {
            work,
            root,
            all: inputs.iter().collect(),
            train: pick(&split.train),
            measure: pick(&split.measure),
        }
    }

    /// What `of` finds in each file, added up over all files and over the measure split.
    pub fn found(&self, of: fn(&Input) -> images::Found) -> Images {
        let sum = |set: &[&Input]| {
            set.iter().fold(images::Found::default(), |found, &input| {
                found.and(of(input))
            })
        };
        Images {
            all: sum(&self.all),
            measure: sum(&self.measure),
        }
    }

    fn files(&self, files: Files) -> &[&Input] {
        match files {
            Files::All => &self.all,
            Files::Measure => &self.measure,
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.work.join(name)
    }
}

/// What training gave.
#[derive(Debug, Clone, Copy)]
struct Training {
    dictionary_bytes: u64,
    usage: Usage,
}

/// What one mode gave: sizes, usages and matches added up over the files that went through,
/// and the files that failed.
#[derive(Debug, Default)]
struct Sizes {
    packed_bytes: u64,
    /// The packed bytes per kind of stream, added up over the round trips that reported them.
    streams: StreamBytes,
    /// Whether a round trip did not report them: then the run has none.
    streams_missing: bool,
    pack: Usage,
    unpack: Usage,
    search: Option<Found>,
    back: Back,
    files_failed: usize,
    failed_bytes: u64,
    failure: Option<String>,
    fetched: Vec<Fetched>,
}

impl Sizes {
    fn add(&mut self, trip: Trip) {
        self.packed_bytes = self.packed_bytes.saturating_add(trip.packed_bytes);
        match trip.streams {
            Some(streams) => self.streams = self.streams.and(streams),
            None => self.streams_missing = true,
        }
        self.pack = self.pack.and(trip.pack);
        self.unpack = self.unpack.and(trip.unpack);
    }

    fn found(&mut self, found: Option<Found>) {
        self.search = found.map(|found| found.and(self.search.unwrap_or_default()));
    }

    /// A file whose pack or unpack failed: it did not come back.
    fn fail(&mut self, input: &Input, error: String) {
        self.files_failed = self.files_failed.saturating_add(1);
        self.failed_bytes = self.failed_bytes.saturating_add(input.bytes);
        self.failure.get_or_insert(error);
    }
}

/// What a search gave: its usage and the number of matches.
#[derive(Debug, Default, Clone, Copy)]
struct Found {
    usage: Usage,
    count: u64,
}

impl Found {
    fn and(self, other: Self) -> Self {
        Self {
            usage: self.usage.and(other.usage),
            count: self.count.saturating_add(other.count),
        }
    }
}

/// Why a run has no numbers, and whether its files did not come back: a pack or unpack failed
/// (see [`BitExact`]). Version, training, tar and search failures say nothing about that.
#[derive(Debug)]
struct Failure {
    error: String,
    lost: bool,
}

impl Failure {
    fn before(error: String) -> Self {
        Self { error, lost: false }
    }

    fn lost(error: String) -> Self {
        Self { error, lost: true }
    }
}

/// How many files came back byte-identical, and how many only JSON-equal.
#[derive(Debug, Default, Clone, Copy)]
struct Back {
    identical: usize,
    json_equal: usize,
}

impl Back {
    fn and(self, other: Self) -> Self {
        Self {
            identical: self.identical.saturating_add(other.identical),
            json_equal: self.json_equal.saturating_add(other.json_equal),
        }
    }
}

/// One round trip: the packed size, per kind of stream if the pack reported it, and the usage
/// of each command.
#[derive(Debug, Clone, Copy)]
struct Trip {
    packed_bytes: u64,
    streams: Option<StreamBytes>,
    pack: Usage,
    unpack: Usage,
}

/// Measures `tool` in its modes. A step that fails ends the run with its error, except a pack
/// or unpack of one file in per-file mode: that file is counted as failed and the others go on.
/// The other runs go on.
pub fn tool(tool: &Tool, bench: &Bench) -> (ToolInfo, Vec<Run>) {
    let version = exec::version(&tool.version).map_err(|err| format!("version: {err}"));
    let training = match &version {
        Ok(_) => train(tool, bench).map_err(|err| format!("train: {err}")),
        Err(err) => Err(err.clone()),
    };
    let set = bench.files(tool.files);
    let modes = tool.modes();
    let runs: Vec<Run> = Mode::ALL
        .into_iter()
        .filter(|mode| modes.contains(mode))
        .map(|mode| {
            let measured = training
                .clone()
                .map_err(Failure::before)
                .and_then(|training| measure_mode(mode, tool, bench, training));
            Run {
                tool: tool.name.clone(),
                mode,
                files: tool.files,
                file_count: set.len(),
                original_bytes: set.iter().map(|input| input.bytes).sum(),
                threads: tool.threads,
                outcome: measured.map_or_else(
                    |failure| Outcome::Failed {
                        error: failure.error,
                        lost: failure.lost,
                    },
                    Outcome::Measured,
                ),
            }
        })
        .collect();
    let info = ToolInfo {
        name: tool.name.clone(),
        version: version.ok(),
        bit_exact: BitExact::of(&runs),
        threads: tool.threads,
        files: tool.files,
        modes,
        train: tool.train.clone(),
        pack: tool.pack.clone().unwrap_or_default(),
        unpack: tool.unpack.clone().unwrap_or_default(),
        search: tool.search.clone(),
        append: tool.append.clone(),
        unpack_archive: tool.unpack_archive.clone(),
        fetch: tool.fetch.clone(),
        search_archive: tool.search_archive.clone(),
    };
    (info, runs)
}

/// One mode of a tool, after training.
fn measure_mode(
    mode: Mode,
    tool: &Tool,
    bench: &Bench,
    training: Option<Training>,
) -> Result<Measured, Failure> {
    let set = bench.files(tool.files);
    let sizes = match mode {
        Mode::Tar => whole(tool, bench, set)?,
        Mode::PerFile => each(tool, bench, set)?,
        Mode::Appended => appended(tool, bench, set)?,
    };
    let dictionary_bytes = training.map_or(0, |training| training.dictionary_bytes);
    Ok(Measured {
        packed_bytes: sizes.packed_bytes,
        streams: (!sizes.streams_missing).then(|| Box::new(sizes.streams)),
        dictionary_bytes,
        total_bytes: sizes.packed_bytes.saturating_add(dictionary_bytes),
        train_seconds: training.map(|training| training.usage.time.as_secs_f64()),
        train_peak_kib: training.map(|training| training.usage.peak_kib),
        pack_seconds: sizes.pack.time.as_secs_f64(),
        pack_peak_kib: sizes.pack.peak_kib,
        unpack_seconds: sizes.unpack.time.as_secs_f64(),
        unpack_peak_kib: sizes.unpack.peak_kib,
        search_seconds: sizes.search.map(|found| found.usage.time.as_secs_f64()),
        search_peak_kib: sizes.search.map(|found| found.usage.peak_kib),
        search_count: sizes.search.map(|found| found.count),
        files_identical: sizes.back.identical,
        files_json_equal: sizes.back.json_equal,
        files_failed: sizes.files_failed,
        failed_bytes: sizes.failed_bytes,
        failure: sizes.failure,
        fetched: sizes.fetched,
    })
}

/// Cuts the training files into samples and runs the training command of `tool`, if it has
/// one. The samples are removed again; the dictionary stays for pack and unpack.
fn train(tool: &Tool, bench: &Bench) -> io::Result<Option<Training>> {
    let Some(command) = &tool.train else {
        return Ok(None);
    };
    if bench.train.is_empty() {
        return Err(io::Error::other("no file to train on"));
    }
    let samples = bench.path("samples");
    write_samples(&samples, &bench.train)?;
    let dict = bench.path("dict");
    remove(&dict);
    let threads = tool.threads.to_string();
    let vars = [
        ("SAMPLES", samples.as_os_str()),
        ("DICT", dict.as_os_str()),
        ("THREADS", OsStr::new(&threads)),
    ];
    let usage = exec::measure(command, &vars, &bench.path("peak"))?;
    fs::remove_dir_all(&samples)?;
    let dictionary_bytes = fs::metadata(&dict)?.len();
    Ok(Some(Training {
        dictionary_bytes,
        usage,
    }))
}

/// Writes the samples of `files` into the new directory `dir`, one file each, numbered.
fn write_samples(dir: &Path, files: &[&Input]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut count = 0_usize;
    let mut write = |sample: Vec<u8>| {
        count = count.saturating_add(1);
        fs::write(dir.join(format!("{count:08}")), sample)
    };
    for input in files {
        let mut reader = BufReader::new(File::open(&input.source)?);
        let mut chunker = Chunker::new(SAMPLE_BYTES);
        let mut line = Vec::new();
        while reader.read_until(b'\n', &mut line)? > 0 {
            chunker.push(&line).map_or(Ok(()), &mut write)?;
            line.clear();
        }
        chunker.finish().map_or(Ok(()), &mut write)?;
    }
    Ok(())
}

/// The files as one tar archive, written once per set of files and kept for the next tool. A
/// file is checked as JSON only when the unpacked archive holds it under its path with other
/// bytes; an archive that does not read back gives no file back.
fn whole(tool: &Tool, bench: &Bench, set: &[&Input]) -> Result<Sizes, Failure> {
    let archive = bench.path(&format!("{}.tar", tool.files.name()));
    if !archive.exists() {
        let written = write_tar(&archive, set);
        written.map_err(|err| Failure::before(format!("tar: {err}")))?;
    }
    let mut sizes = Sizes::default();
    sizes.add(round_trip(tool, bench, &archive).map_err(Failure::lost)?);
    sizes.found(search(tool, bench).map_err(Failure::before)?);
    let unpacked = bench.path("unpacked");
    let digests = read_tar(&unpacked).unwrap_or_default();
    let mut differ = BTreeMap::new();
    for input in set {
        match digests.get(&input.path) {
            Some(sha256) if *sha256 == input.sha256 => {
                sizes.back.identical = sizes.back.identical.saturating_add(1);
            }
            Some(_) => {
                differ.insert(input.path.as_str(), *input);
            }
            None => {}
        }
    }
    if !differ.is_empty() {
        sizes.back.json_equal = json_equal_in_tar(&unpacked, &differ).unwrap_or_default();
    }
    Ok(sizes)
}

/// How many files of `differ`, by their path in the tar archive, hold the same JSON records as
/// their original.
fn json_equal_in_tar(archive: &Path, differ: &BTreeMap<&str, &Input>) -> io::Result<usize> {
    let mut count = 0_usize;
    let walked = walk_tar(archive, |path, content| {
        let equal = match differ.get(path) {
            Some(input) => same_records(&input.source, content)?,
            None => false,
        };
        count = count.saturating_add(usize::from(equal));
        Ok(())
    });
    walked.map(|()| count)
}

/// The files one by one: sizes and times added up, the largest peak. A file whose pack or
/// unpack fails is counted as failed and left out of the numbers; when every file fails, the
/// run fails with the first error.
fn each(tool: &Tool, bench: &Bench, set: &[&Input]) -> Result<Sizes, Failure> {
    let mut sizes = Sizes::default();
    let unpacked = bench.path("unpacked");
    for input in set {
        match round_trip(tool, bench, &input.source) {
            Ok(trip) => {
                sizes.add(trip);
                sizes.back = sizes.back.and(came_back(input, &unpacked));
                sizes.found(search(tool, bench).map_err(Failure::before)?);
            }
            Err(error) => sizes.fail(input, error),
        }
    }
    if sizes.files_failed == set.len() {
        return Err(Failure::lost(sizes.failure.unwrap_or_default()));
    }
    Ok(sizes)
}

/// How the file `unpacked` came back: byte-identical, only JSON-equal, or neither.
fn came_back(input: &Input, unpacked: &Path) -> Back {
    let back = File::open(unpacked).and_then(digest);
    if back.is_ok_and(|(_, sha256)| sha256 == input.sha256) {
        return Back {
            identical: 1,
            json_equal: 0,
        };
    }
    let equal = File::open(unpacked)
        .and_then(|file| same_records(&input.source, BufReader::new(file)))
        .unwrap_or(false);
    Back {
        identical: 0,
        json_equal: usize::from(equal),
    }
}

/// Whether `unpacked` holds the same JSON records as the file `original`.
fn same_records(original: &Path, unpacked: impl BufRead) -> io::Result<bool> {
    let original = BufReader::new(File::open(original)?);
    equal::json_equal(original, unpacked)
}

/// Packs `input` to `packed` and unpacks that to `unpacked` in the scratch directory; both and
/// the file `$STREAMS` are removed first. Returns the packed size, per kind of stream when the
/// pack wrote them to `$STREAMS`, and the usage of both commands.
fn round_trip(tool: &Tool, bench: &Bench, input: &Path) -> Result<Trip, String> {
    let (packed, unpacked) = (bench.path("packed"), bench.path("unpacked"));
    let streams = bench.path("streams");
    for path in [&packed, &unpacked, &streams] {
        remove(path);
    }
    let pack = tool.pack.as_deref().unwrap_or_default();
    let pack = step(tool, bench, ("pack", pack), input, &packed)?;
    let packed_bytes = fs::metadata(&packed).map_err(|err| format!("pack: no output: {err}"))?;
    let streams = stream_bytes(&streams, packed_bytes.len())?;
    let unpack = tool.unpack.as_deref().unwrap_or_default();
    let unpack = step(tool, bench, ("unpack", unpack), &packed, &unpacked)?;
    Ok(Trip {
        packed_bytes: packed_bytes.len(),
        streams,
        pack,
        unpack,
    })
}

/// The packed bytes per kind of stream that a pack wrote to `path`, as `bench proto pack
/// --streams` writes them; `None` when it wrote none. An error when they do not read or do not
/// add up to the `packed` size.
fn stream_bytes(path: &Path, packed: u64) -> Result<Option<StreamBytes>, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Ok(None);
    };
    let streams: StreamBytes =
        serde_json::from_str(&text).map_err(|err| format!("pack: $STREAMS: {err}"))?;
    let total = streams.total();
    if total != packed {
        return Err(format!(
            "pack: $STREAMS adds up to {total} bytes, the output has {packed}"
        ));
    }
    Ok(Some(streams))
}

/// Runs the search of `tool`, if it has one, on `packed` in the scratch directory. `$OUT` is
/// the file `found`, removed first, in which the command must leave the number of matches:
/// writing the count to a file keeps tools such as GNU grep from stopping at the first match,
/// which they do when the output goes nowhere.
fn search(tool: &Tool, bench: &Bench) -> Result<Option<Found>, String> {
    let Some(command) = &tool.search else {
        return Ok(None);
    };
    let packed = bench.path("packed");
    count(
        tool,
        bench,
        ("search", command),
        &[("IN", packed.as_os_str())],
    )
    .map(Some)
}

/// Runs the search `command` with `vars` and `$OUT` set to the file `found`, removed first, and
/// reads back the number of matches it left there.
fn count(
    tool: &Tool,
    bench: &Bench,
    (name, command): (&str, &str),
    vars: &[(&str, &OsStr)],
) -> Result<Found, String> {
    let found = bench.path("found");
    remove(&found);
    let mut vars = vars.to_vec();
    vars.push(("OUT", found.as_os_str()));
    let usage = command_usage(tool, bench, (name, command), &vars)?;
    let text = fs::read_to_string(&found).unwrap_or_default();
    let count = text
        .trim()
        .parse()
        .map_err(|_| format!("{name}: no count of matches in $OUT"))?;
    Ok(Found { usage, count })
}

/// The files appended to an archive in the scratch directory one call each, in path order:
/// the size of the archive directory, the time of every call added up, the largest peak. Then
/// the archive unpacked whole and every file compared, the smallest, the median and the
/// largest file fetched one at a time and compared, and the archive searched once. A step that
/// fails ends the run; so does a fetched file that does not come back byte for byte.
fn appended(tool: &Tool, bench: &Bench, set: &[&Input]) -> Result<Sizes, Failure> {
    let commands = tool.archive().unwrap_or_default();
    let archive = bench.path("archive");
    let _ = fs::remove_dir_all(&archive);
    let mut sizes = Sizes {
        streams_missing: true,
        ..Sizes::default()
    };
    for input in set {
        let file = bench.root.join(&input.path);
        let vars = [
            ("IN", file.as_os_str()),
            ("NAME", OsStr::new(&input.path)),
            ("ROOT", bench.root.as_os_str()),
        ];
        let usage = archive_step(tool, bench, ("append", commands.append), &vars);
        sizes.pack = sizes.pack.and(usage.map_err(Failure::lost)?);
    }
    let bytes = directory_bytes(&archive);
    sizes.packed_bytes = bytes.map_err(|err| Failure::lost(format!("append: {err}")))?;
    let unpacked = bench.path("unpacked-archive");
    let _ = fs::remove_dir_all(&unpacked);
    let vars = [("OUT", unpacked.as_os_str())];
    let usage = archive_step(tool, bench, ("unpack_archive", commands.unpack), &vars);
    sizes.unpack = usage.map_err(Failure::lost)?;
    for input in set {
        sizes.back = sizes
            .back
            .and(came_back(input, &unpacked.join(&input.path)));
    }
    for (pick, input) in picks(set) {
        sizes
            .fetched
            .push(fetch(tool, bench, commands.fetch, pick, input)?);
    }
    let vars = [("ARCHIVE", archive.as_os_str())];
    let found = count(tool, bench, ("search_archive", commands.search), &vars);
    sizes.search = Some(found.map_err(Failure::before)?);
    Ok(sizes)
}

/// The smallest, the median and the largest of `set`: sorted by size, ties in path order, the
/// first, the one in the middle (the lower one of two) and the last.
fn picks<'a>(set: &[&'a Input]) -> Vec<(Pick, &'a Input)> {
    let mut sorted = set.to_vec();
    sorted.sort_by_key(|input| input.bytes);
    let last = sorted.len().saturating_sub(1);
    let middle = last.checked_div(2).unwrap_or_default();
    [
        (Pick::Smallest, 0),
        (Pick::Median, middle),
        (Pick::Largest, last),
    ]
    .into_iter()
    .filter_map(|(pick, index)| sorted.get(index).map(|&input| (pick, input)))
    .collect()
}

/// Fetches `input` from the archive with `command`: its time and peak, and the bytes read that
/// the command wrote to `$READ`. An error when the command fails or the file does not come back
/// byte for byte, or when `$READ` holds no number.
fn fetch(
    tool: &Tool,
    bench: &Bench,
    command: &str,
    pick: Pick,
    input: &Input,
) -> Result<Fetched, Failure> {
    let (out, read) = (bench.path("fetched"), bench.path("read"));
    remove(&out);
    remove(&read);
    let vars = [
        ("NAME", OsStr::new(&input.path)),
        ("OUT", out.as_os_str()),
        ("READ", read.as_os_str()),
    ];
    let usage = archive_step(tool, bench, ("fetch", command), &vars).map_err(Failure::lost)?;
    let back = File::open(&out).and_then(digest);
    if !back.is_ok_and(|(_, sha256)| sha256 == input.sha256) {
        let name = pick.name();
        let error = format!("fetch: the {name} file did not come back byte for byte");
        return Err(Failure::lost(error));
    }
    let text = fs::read_to_string(&read).unwrap_or_default();
    let read_bytes = text.trim().parse().ok();
    let read_bytes = read_bytes.ok_or_else(|| "fetch: no count of bytes read in $READ".to_owned());
    Ok(Fetched {
        file: pick,
        original_bytes: input.bytes,
        seconds: usage.time.as_secs_f64(),
        peak_kib: usage.peak_kib,
        read_bytes: read_bytes.map_err(Failure::before)?,
    })
}

/// Runs the step `name` of the mode appended with `command`, `vars` and `$ARCHIVE` set.
fn archive_step(
    tool: &Tool,
    bench: &Bench,
    name_command: (&str, &str),
    vars: &[(&str, &OsStr)],
) -> Result<Usage, String> {
    let archive = bench.path("archive");
    let mut vars = vars.to_vec();
    vars.push(("ARCHIVE", archive.as_os_str()));
    command_usage(tool, bench, name_command, &vars)
}

/// The bytes of every file below `dir`.
fn directory_bytes(dir: &Path) -> io::Result<u64> {
    let mut total = 0_u64;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let bytes = if entry.file_type()?.is_dir() {
            directory_bytes(&entry.path())?
        } else {
            entry.metadata()?.len()
        };
        total = total.saturating_add(bytes);
    }
    Ok(total)
}

/// Runs the step `name` with `command` under GNU time, with `$IN` and `$OUT`, `$DICT`,
/// `$STREAMS` and `$THREADS` set.
fn step(
    tool: &Tool,
    bench: &Bench,
    name_command: (&str, &str),
    from: &Path,
    to: &Path,
) -> Result<Usage, String> {
    let streams = bench.path("streams");
    let vars = [
        ("IN", from.as_os_str()),
        ("OUT", to.as_os_str()),
        ("STREAMS", streams.as_os_str()),
    ];
    command_usage(tool, bench, name_command, &vars)
}

/// Runs the step `name` with `command` under GNU time, with `vars`, `$DICT` and `$THREADS` set;
/// an error names the step.
fn command_usage(
    tool: &Tool,
    bench: &Bench,
    (name, command): (&str, &str),
    vars: &[(&str, &OsStr)],
) -> Result<Usage, String> {
    let (dict, threads) = (bench.path("dict"), tool.threads.to_string());
    let mut vars = vars.to_vec();
    vars.extend([
        ("DICT", dict.as_os_str()),
        ("THREADS", OsStr::new(&threads)),
    ]);
    exec::measure(command, &vars, &bench.path("peak")).map_err(|err| format!("{name}: {err}"))
}

/// Removes a file that may not be there.
fn remove(path: &Path) {
    let _ = fs::remove_file(path);
}

/// Writes the files in their order as a tar archive (see [`tar`]), through a scratch file that
/// is renamed when complete.
fn write_tar(archive: &Path, set: &[&Input]) -> io::Result<()> {
    let partial = archive.with_extension("partial");
    let mut out = BufWriter::new(File::create(&partial)?);
    for input in set {
        let header = tar::header(&input.path, input.bytes).map_err(io::Error::other)?;
        out.write_all(&header)?;
        let copied = io::copy(&mut File::open(&input.source)?, &mut out)?;
        if copied != input.bytes {
            return Err(io::Error::other("a file changed while it was archived"));
        }
        io::copy(&mut io::repeat(0).take(tar::padding(copied)), &mut out)?;
    }
    // The end of the archive: two blocks of zero bytes.
    out.write_all(&[0; 1024])?;
    out.into_inner()?.sync_all()?;
    fs::rename(partial, archive)
}

/// The SHA-256 of every file in a tar archive as [`write_tar`] writes it.
fn read_tar(archive: &Path) -> io::Result<BTreeMap<String, [u8; 32]>> {
    let mut files = BTreeMap::new();
    walk_tar(archive, |path, content| {
        let (_, sha256) = digest(content)?;
        files.insert(path.to_owned(), sha256);
        Ok(())
    })?;
    Ok(files)
}

/// Calls `visit` with the path and the content of every file in a tar archive as [`write_tar`]
/// writes it; what `visit` leaves unread is skipped. Anything else is an error: a header that
/// does not parse, a short file, or bytes after the two zero blocks.
fn walk_tar(
    archive: &Path,
    mut visit: impl FnMut(&str, &mut dyn BufRead) -> io::Result<()>,
) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(archive)?);
    let mut block = [0; tar::BLOCK];
    loop {
        reader.read_exact(&mut block)?;
        let Some((path, size)) = tar::parse(&block).map_err(io::Error::other)? else {
            break;
        };
        let mut content = (&mut reader).take(size);
        visit(&path, &mut content)?;
        io::copy(&mut content, &mut io::sink())?;
        let short = content.limit();
        let skipped = io::copy(&mut (&mut reader).take(tar::padding(size)), &mut io::sink())?;
        if short != 0 || skipped != tar::padding(size) {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
    }
    reader.read_exact(&mut block)?;
    let mut rest = Vec::new();
    reader.read_to_end(&mut rest)?;
    if block.iter().any(|&byte| byte != 0) || !rest.is_empty() {
        return Err(io::Error::other("bytes after the end of the archive"));
    }
    Ok(())
}

/// The size and SHA-256 of everything `reader` gives.
pub fn digest(mut reader: impl Read) -> io::Result<(u64, [u8; 32])> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    let mut total = 0_u64;
    loop {
        let read = reader.read(&mut buffer)?;
        let Some(data) = buffer.get(..read).filter(|data| !data.is_empty()) else {
            break;
        };
        hasher.update(data);
        total = total.saturating_add(u64::try_from(read).unwrap_or(u64::MAX));
    }
    Ok((total, hasher.finalize().into()))
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("agentar-measure-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch directory");
        dir
    }

    fn input(dir: &Path, path: &str, content: &[u8]) -> Input {
        let source = dir.join("in").join(path);
        fs::create_dir_all(source.parent().expect("a parent")).expect("directories");
        fs::write(&source, content).expect("a file");
        let (bytes, sha256) = digest(content).expect("in memory");
        Input {
            path: path.to_owned(),
            source,
            bytes,
            sha256,
            images: images::Found::default(),
            opaque: images::Found::default(),
        }
    }

    #[test]
    fn tar_extracts_the_same_files_and_reads_back() {
        let dir = scratch("tar");
        let long = format!("{}/{}.jsonl", "d".repeat(120), "f".repeat(60));
        let inputs = [
            input(&dir, "a/one.jsonl", b"{\"a\":1}\n"),
            input(&dir, "empty.jsonl", b""),
            input(&dir, "b/c/block.jsonl", &[b'x'; 512]),
            input(&dir, &long, b"{}"),
        ];
        let set: Vec<&Input> = inputs.iter().collect();
        let archive = dir.join("all.tar");
        write_tar(&archive, &set).expect("written");
        let read = read_tar(&archive).expect("read back");
        assert_eq!(read.len(), inputs.len());
        for input in &inputs {
            assert_eq!(read.get(&input.path), Some(&input.sha256), "{}", input.path);
        }
        // A tar program extracts exactly the same files.
        let out = dir.join("out");
        fs::create_dir(&out).expect("output directory");
        let status = Command::new("tar")
            .arg("-xf")
            .arg(&archive)
            .arg("-C")
            .arg(&out)
            .status()
            .expect("tar starts");
        assert!(status.success());
        for input in &inputs {
            assert_eq!(
                fs::read(out.join(&input.path)).unwrap(),
                fs::read(&input.source).unwrap()
            );
        }
        // The same files give the same bytes.
        let again = dir.join("again.tar");
        write_tar(&again, &set).expect("written");
        assert_eq!(fs::read(&archive).unwrap(), fs::read(&again).unwrap());
        fs::remove_dir_all(&dir).expect("cleaned up");
    }

    #[test]
    fn broken_archives_are_errors() {
        let dir = scratch("broken");
        let inputs = [input(&dir, "a.jsonl", b"{\"a\":1}\n")];
        let set: Vec<&Input> = inputs.iter().collect();
        let archive = dir.join("all.tar");
        write_tar(&archive, &set).expect("written");
        let bytes = fs::read(&archive).unwrap();
        let broken = dir.join("broken.tar");
        let cases: [(&str, Vec<u8>); 5] = [
            ("trailing byte", [bytes.clone(), vec![b'\n']].concat()),
            ("short end", bytes[..bytes.len().saturating_sub(1)].to_vec()),
            ("short file", bytes[..516].to_vec()),
            ("short padding", bytes[..600].to_vec()),
            ("not tar", vec![1; 2048]),
        ];
        for (name, content) in cases {
            fs::write(&broken, content).unwrap();
            assert!(read_tar(&broken).is_err(), "{name}");
        }
        let mut second_end = bytes.clone();
        let at = second_end.len().saturating_sub(1);
        second_end[at] = 1;
        fs::write(&broken, second_end).unwrap();
        assert!(read_tar(&broken).is_err(), "second end block not zero");
        fs::remove_dir_all(&dir).expect("cleaned up");
    }

    #[test]
    fn a_file_that_changes_while_archived_is_an_error() {
        let dir = scratch("changed");
        let mut inputs = [input(&dir, "a.jsonl", b"{\"a\":1}\n")];
        inputs[0].bytes = 1;
        let set: Vec<&Input> = inputs.iter().collect();
        let err = write_tar(&dir.join("all.tar"), &set).expect_err("changed");
        assert_eq!(err.to_string(), "a file changed while it was archived");
        fs::remove_dir_all(&dir).expect("cleaned up");
    }

    #[test]
    fn digest_counts_and_hashes() {
        let (bytes, sha256) = digest(&b"abc"[..]).expect("in memory");
        assert_eq!(bytes, 3);
        assert_eq!(
            sha256[..4],
            [0xba, 0x78, 0x16, 0xbf],
            "SHA-256 of abc starts with ba7816bf"
        );
    }
}
