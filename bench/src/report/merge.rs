//! The values of several runs on the same test set as the values of one, for
//! `bench report --merge`: a list that takes longer than one run is measured as several shorter
//! lists, perhaps on other machines, and read as one again. Pure.

use std::mem;

use crate::run::{BitExact, Mode, Outcome, Run, Source, ToolInfo, Values};

/// One run to merge: the name of its directory and its values.
pub type Part = (String, Values);

/// A run with its run on the files without images, if the files hold images.
type Pair = (Run, Option<Run>);

/// Merges the runs in the order given. They must be on the same test set with the same split,
/// images and prototype counts, with no input changed, and not merged themselves. A tool keeps
/// its entry of the first run that lists it; a later run must list it with the same entry but
/// for its modes. Each tool and mode takes its run, with and without images, from the first
/// run that has it; a later one must have been measured with the same total bytes, with and
/// without images, else the runs disagree. The runs are ordered as the tools, tar before per
/// file; the verdict of each tool is the worst of the runs its runs were taken from. The date is the latest, the
/// machine that of the first run, and `merged` names every run with its day, its machine and
/// the runs taken from it.
pub fn merge(first: Part, rest: Vec<Part>) -> Result<Values, String> {
    let (first_name, mut merged) = first;
    usable(&first_name, &merged)?;
    let mut pairs = Vec::new();
    let tools = mem::take(&mut merged.tools);
    let runs = mem::take(&mut merged.runs);
    let without = mem::take(&mut merged.runs_without_images);
    let source = named(&first_name, &merged);
    take(&mut merged, &mut pairs, (source, tools, runs, without))?;
    for (name, mut values) in rest {
        usable(&name, &values)?;
        same(&merged, &values)
            .map_err(|what| format!("{name}: another {what} than {first_name}"))?;
        let source = named(&name, &values);
        merged.date = merged.date.max(mem::take(&mut values.date));
        let part = (
            source,
            values.tools,
            values.runs,
            values.runs_without_images,
        );
        take(&mut merged, &mut pairs, part)?;
    }
    let order = |(run, _): &Pair| {
        let tool = merged.tools.iter().position(|tool| tool.name == run.tool);
        (tool, run.mode == Mode::PerFile)
    };
    pairs.sort_by_key(order);
    for tool in &mut merged.tools {
        tool.modes.sort_by_key(|mode| *mode == Mode::PerFile);
    }
    let (runs, without): (Vec<Run>, Vec<Option<Run>>) = pairs.into_iter().unzip();
    merged.runs = runs;
    merged.runs_without_images = without.into_iter().flatten().collect();
    Ok(merged)
}

/// A run that can be merged: no input changed during it, and not merged itself.
fn usable(name: &str, values: &Values) -> Result<(), String> {
    if values.inputs_changed > 0 {
        return Err(format!(
            "{name}: {} input files changed during the run",
            values.inputs_changed
        ));
    }
    if !values.merged.is_empty() {
        return Err(format!("{name}: merged already, merge the runs it names"));
    }
    Ok(())
}

/// What the runs must share, else its name.
fn same(merged: &Values, values: &Values) -> Result<(), &'static str> {
    if merged.testset != values.testset {
        Err("test set")
    } else if merged.split != values.split {
        Err("split")
    } else if merged.images != values.images {
        Err("count of images")
    } else if merged.proto != values.proto {
        Err("prototype count")
    } else {
        Ok(())
    }
}

/// The run named in `merged`, before any of its runs is taken.
fn named(name: &str, values: &Values) -> Source {
    Source {
        run: name.to_owned(),
        date: values.date.clone(),
        machine: values.machine.clone(),
        taken: Vec::new(),
    }
}

/// Takes the tools and the runs of one run that are not there yet, and names it in `merged`.
fn take(
    merged: &mut Values,
    pairs: &mut Vec<Pair>,
    (mut source, tools, runs, without): (Source, Vec<ToolInfo>, Vec<Run>, Vec<Run>),
) -> Result<(), String> {
    let verdicts: Vec<(String, Option<BitExact>)> = tools
        .iter()
        .map(|tool| (tool.name.clone(), tool.bit_exact))
        .collect();
    for tool in tools {
        match merged.tools.iter().find(|known| known.name == tool.name) {
            Some(known) if !same_entry(known, &tool) => {
                return Err(format!(
                    "{}: tool '{}' is listed otherwise than in an earlier run",
                    source.run, tool.name
                ));
            }
            Some(_) => {}
            None => merged.tools.push(ToolInfo {
                modes: Vec::new(),
                bit_exact: None,
                ..tool
            }),
        }
    }
    let mut without = without.into_iter();
    for run in runs {
        let pair = (run, without.next());
        let known = pairs
            .iter()
            .find(|(known, _)| known.tool == pair.0.tool && known.mode == pair.0.mode);
        if let Some(known) = known {
            if !agree(known, &pair) {
                return Err(format!(
                    "{}: tool '{}' in mode {} has other total bytes than in an earlier run",
                    source.run,
                    pair.0.tool,
                    pair.0.mode.name()
                ));
            }
            continue;
        }
        let verdict = verdicts
            .iter()
            .find(|(name, _)| *name == pair.0.tool)
            .and_then(|(_, verdict)| *verdict);
        let tools = merged.tools.iter_mut();
        tools
            .filter(|tool| tool.name == pair.0.tool)
            .for_each(|tool| {
                tool.modes.push(pair.0.mode);
                tool.bit_exact = tool.bit_exact.max(verdict);
            });
        source
            .taken
            .push(format!("{} ({})", pair.0.tool, pair.0.mode.name()));
        pairs.push(pair);
    }
    merged.merged.push(source);
    Ok(())
}

/// The same entry of the list, whatever its modes and its verdict.
fn same_entry(known: &ToolInfo, tool: &ToolInfo) -> bool {
    known.version == tool.version
        && known.threads == tool.threads
        && known.files == tool.files
        && known.train == tool.train
        && known.pack == tool.pack
        && known.unpack == tool.unpack
        && known.search == tool.search
}

/// Two runs of the same tool and mode that were both measured with the same total bytes, with
/// and without images.
fn agree((run, without): &Pair, (other, other_without): &Pair) -> bool {
    total(run).is_some()
        && total(run) == total(other)
        && without.as_ref().and_then(total) == other_without.as_ref().and_then(total)
}

/// The total bytes of a measured run.
fn total(run: &Run) -> Option<u64> {
    match &run.outcome {
        Outcome::Measured(measured) => Some(measured.total_bytes),
        Outcome::Failed { .. } => None,
    }
}

#[cfg(test)]
#[path = "merge/tests.rs"]
mod tests;
