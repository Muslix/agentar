//! `bench run`: analyses a test set as `bench analyze` does, measures every tool of the list on
//! it, the files as one tar archive and file by file, and for a tool with the commands of an
//! archive appended one by one to it, checks that every file comes back (byte for byte, or else
//! as the same JSON records), and writes `results/<date>-<testset>/` with
//! `analysis.json`, `analysis.md`, `values.json`, `values.md` and the `report.md` of
//! `bench report`: one directory, one date. `values.json` also holds what the field-stream
//! prototype (`bench proto`) finds in the test set, the base64 images in it, and, when there are
//! any, every run again on the files with the images left out; and the opaque base64 in it (base64
//! that is not an image) and, when there is any, the runs of the baseline again on the files with
//! the images and the opaque base64 left out.

mod equal;
mod exec;
mod measure;
mod render;
mod split;
mod tar;
mod tools;

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{self, Path, PathBuf};

/// The clock of `bench proto --timings`.
pub use exec::stopwatch;
use measure::{Bench, Input};
/// The layout of `values.json` and the cells `values.md` shares with the report, for
/// `bench report`.
pub use render::{
    BitExact, FORMAT, Fetched, Images, Machine, Measured, Opaque, Outcome, Run, Source, SplitInfo,
    ToolInfo, Values, json, machine_table, packed_original, ratio, strings,
};
use split::Split;
use tools::Tool;
pub use tools::{Files, Mode};

use crate::analyze::opaque;
use crate::images::{self, Found};
use crate::{analyze, proto, report, sources, testset};

/// How the files of a run are written again: [`images::strip_all`] or [`opaque::strip_all`].
type Strip = fn(&mut dyn BufRead, &mut dyn Write) -> io::Result<Found>;

/// Arguments of `bench run`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Name of the test set: the files in testdata/<TESTSET>/
    testset: String,
    /// JSON file with the tools to measure, instead of the built-in list (bench/tools.json,
    /// which shows the layout)
    #[arg(long, value_name = "FILE")]
    tools: Option<PathBuf>,
}

/// Measures every tool and writes the results. Returns the Markdown table to print, or an
/// error when the run could not start or a run failed (the results are written then too).
pub fn run(args: &Args) -> Result<String, String> {
    let tools = list(args)?;
    let name = &args.testset;
    testset::check_name(name)?;
    let dir = Path::new("testdata").join(name);
    let inputs = at(&dir, inputs(&dir))?;
    let analysis = at(&dir, analyze::both(&dir))?;
    let proto = at(&dir, proto::totals(&dir))?;
    let date = exec::today();
    let results = Path::new("results").join(format!("{date}-{name}"));
    let raw = Path::new("results/raw").join(format!("{date}-{name}"));
    // Absolute, so that a command may change its directory (the mode appended).
    let (work, root) = (
        at(&raw, path::absolute(&raw))?,
        at(&dir, path::absolute(&dir))?,
    );
    let paths: Vec<String> = inputs.iter().map(|input| input.path.clone()).collect();
    let split = split::split(&paths);
    let bench = Bench::new(&work, &root, &inputs, &split);
    let sizes = |set: &[&Input]| -> Vec<u64> { set.iter().map(|input| input.bytes).collect() };
    let mut values = Values {
        format: render::FORMAT,
        testset: name.clone(),
        date,
        machine: exec::machine(),
        split: SplitInfo::of(&sizes(&bench.train), &sizes(&bench.measure)),
        inputs_changed: 0,
        tools: Vec::new(),
        runs: Vec::new(),
        proto: Some(proto),
        images: Some(bench.found(|input| input.images)),
        runs_without_images: Vec::new(),
        opaque_base64: None,
        merged: Vec::new(),
    };
    at(&work, scratch(&work))?;
    for tool in &tools {
        let (info, runs) = measure::tool(tool, &bench);
        values.tools.push(info);
        values.runs.extend(runs);
    }
    let without = without_images(&tools, &inputs, &split, &work);
    values.runs_without_images = at(&work, without)?;
    let names = report::baselines(&values.tools);
    let baselines: Vec<&Tool> = tools
        .iter()
        .filter(|tool| names.iter().any(|&(_, name)| name == tool.name))
        .collect();
    let found = bench.found(|input| input.opaque);
    let without = without_opaque(&baselines, &inputs, &split, &work);
    values.opaque_base64 = Some(Opaque {
        all: found.all,
        measure: found.measure,
        runs: at(&work, without)?,
    });
    let _ = fs::remove_dir_all(&work);
    values.inputs_changed = changed(&inputs);
    let table = render::markdown(&values);
    at(&results, write(&results, &values, &table, &analysis))?;
    report::write(&results, &values)?;
    verdict(&values, inputs.len(), &results, table)
}

/// The tools of the list `args` names, or of the built-in list.
fn list(args: &Args) -> Result<Vec<Tool>, String> {
    match &args.tools {
        None => tools::parse(tools::BUILT_IN),
        Some(path) => at(path, fs::read_to_string(path)).and_then(|text| {
            tools::parse(&text).map_err(|err| format!("{}: {err}", path.display()))
        }),
    }
}

/// Measures every tool again on the files with the characters of every base64 image left out
/// ([`images`]), written to and worked on in `work`. No runs when no file holds an image: the
/// files without images are then the files themselves.
fn without_images(
    tools: &[Tool],
    inputs: &[Input],
    split: &Split,
    work: &Path,
) -> io::Result<Vec<Run>> {
    if inputs.iter().all(|input| input.images.bytes == 0) {
        return Ok(Vec::new());
    }
    let tools: Vec<&Tool> = tools.iter().collect();
    let dir = work.join("without-images");
    again(&tools, inputs, split, &dir, images::strip_all)
}

/// Measures the baselines again on the files with the characters of every base64 image and of
/// every opaque base64 string left out ([`opaque`]), written to and worked on in `work`. No runs
/// when no file holds opaque base64: those files are then the files without images.
fn without_opaque(
    baselines: &[&Tool],
    inputs: &[Input],
    split: &Split,
    work: &Path,
) -> io::Result<Vec<Run>> {
    if inputs.iter().all(|input| input.opaque.bytes == 0) {
        return Ok(Vec::new());
    }
    let dir = work.join("without-opaque");
    again(baselines, inputs, split, &dir, opaque::strip_all)
}

/// Measures `tools` again on the files of `inputs` as `strip` writes them, in `dir`, each under
/// its path.
fn again(
    tools: &[&Tool],
    inputs: &[Input],
    split: &Split,
    dir: &Path,
    strip: Strip,
) -> io::Result<Vec<Run>> {
    let files = dir.join("files");
    fs::create_dir_all(&files)?;
    let mut stripped = Vec::with_capacity(inputs.len());
    for input in inputs {
        let source = files.join(&input.path);
        source.parent().map_or(Ok(()), fs::create_dir_all)?;
        let mut writer = BufWriter::new(File::create(&source)?);
        let mut reader = BufReader::new(File::open(&input.source)?);
        strip(&mut reader, &mut writer)?;
        writer.flush()?;
        let (bytes, sha256) = measure::digest(File::open(&source)?)?;
        stripped.push(Input {
            path: input.path.clone(),
            source,
            bytes,
            sha256,
            images: Found::default(),
            opaque: Found::default(),
        });
    }
    let scratch = dir.join("work");
    fs::create_dir_all(&scratch)?;
    let bench = Bench::new(&scratch, &files, &stripped, split);
    Ok(tools
        .iter()
        .flat_map(|tool| measure::tool(tool, &bench).1)
        .collect())
}

/// The table to print, or the error when a run failed or an input changed; the table is printed
/// then too.
fn verdict(
    values: &Values,
    inputs: usize,
    results: &Path,
    table: String,
) -> Result<String, String> {
    let opaque = values.opaque_base64.iter().flat_map(|opaque| &opaque.runs);
    let runs = || {
        values
            .runs
            .iter()
            .chain(&values.runs_without_images)
            .chain(opaque.clone())
    };
    let failed = runs()
        .filter(|run| matches!(run.outcome, Outcome::Failed { .. }))
        .count();
    let mut problems = Vec::new();
    if failed > 0 {
        problems.push(format!("{failed} of {} runs failed", runs().count()));
    }
    if values.inputs_changed > 0 {
        problems.push(format!(
            "{} of {inputs} input files changed during the run, fetch the test set again",
            values.inputs_changed
        ));
    }
    if problems.is_empty() {
        return Ok(table);
    }
    print!("{table}");
    Err(format!(
        "{}, see {}",
        problems.join("; "),
        results.join("values.json").display()
    ))
}

/// How many inputs no longer have the size and SHA-256 they had before the run: a tool that
/// deletes or rewrites its input would spoil the test set and every run after it.
fn changed(inputs: &[Input]) -> usize {
    inputs
        .iter()
        .filter(|input| {
            let now = File::open(&input.source).and_then(measure::digest);
            !now.is_ok_and(|(bytes, sha256)| bytes == input.bytes && sha256 == input.sha256)
        })
        .count()
}

/// Every regular file below `dir`, sorted by its path below `dir`, with size, SHA-256, its
/// base64 images and its opaque base64.
fn inputs(dir: &Path) -> io::Result<Vec<Input>> {
    let mut inputs = Vec::new();
    for source in sources::list(dir)? {
        for file in source.files {
            let (bytes, sha256) = measure::digest(File::open(&file)?)?;
            let images = images::count_all(&mut BufReader::new(File::open(&file)?))?;
            let opaque = opaque::count_all(&mut BufReader::new(File::open(&file)?))?;
            let path = file.strip_prefix(dir).unwrap_or(&file);
            inputs.push(Input {
                path: path.to_string_lossy().into_owned(),
                source: file.clone(),
                bytes,
                sha256,
                images,
                opaque,
            });
        }
    }
    if inputs.is_empty() {
        return Err(io::Error::other("no files to measure"));
    }
    inputs.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(inputs)
}

/// An empty scratch directory: one left by an earlier run is removed first.
fn scratch(work: &Path) -> io::Result<()> {
    let _ = fs::remove_dir_all(work);
    fs::create_dir_all(work)
}

/// Writes `values.json`, `values.md` and the analysis (JSON and table) into `results`,
/// replacing earlier ones.
fn write(
    results: &Path,
    values: &Values,
    table: &str,
    (analysis_json, analysis_table): &(String, String),
) -> io::Result<()> {
    let json = render::json(values)?;
    fs::create_dir_all(results)?;
    fs::write(results.join("analysis.json"), analysis_json)?;
    fs::write(results.join("analysis.md"), analysis_table)?;
    fs::write(results.join("values.json"), json)?;
    fs::write(results.join("values.md"), table)
}

/// Names the path in an error.
fn at<T>(path: &Path, result: io::Result<T>) -> Result<T, String> {
    result.map_err(|err| format!("{}: {err}", path.display()))
}
