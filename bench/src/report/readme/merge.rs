//! Several runs of `bench run` on the same test set read as one (ADR 0035): only runs on the
//! same test set, on the same machine and with the same split, none with changed inputs, each
//! of another day. A tool in several runs counts from the newest run, whatever the order they
//! are given in; every run is compared with the baseline of its own run. Runs on several test
//! sets are grouped by test set first (ADR 0044). Pure.

use super::is_prototype;
use crate::report::render::{base, baselines};
use crate::run::{Machine, Measured, Run, SplitInfo, ToolInfo, Values};

/// One run of `bench run`: its values and the directory they were read from, as given.
#[derive(Clone, Copy)]
pub struct Source<'a> {
    pub values: &'a Values,
    pub dir: &'a str,
}

/// The runs merged: what they share, their tools and the runs of these tools.
pub struct Merged<'a> {
    pub testset: &'a str,
    /// The dates of the runs, oldest first, each once.
    pub dates: Vec<&'a str>,
    pub machine: &'a Machine,
    pub split: &'a SplitInfo,
    /// The directories of the runs, oldest first.
    pub dirs: Vec<&'a str>,
    /// The name of the baseline of each run, each once (see [`baselines`]).
    pub baselines: Vec<&'a str>,
    /// Every tool once, where it first appears, from the newest run that has it.
    pub tools: Vec<Tool<'a>>,
    /// The runs of these tools, tool by tool.
    pub rows: Vec<Row<'a>>,
}

/// A tool of the merged runs.
pub struct Tool<'a> {
    pub info: &'a ToolInfo,
    /// A prototype whose name before its first comma is that of a prototype listed before it on
    /// the same files in the run it comes from (`bench proto cm, orders and match model only`
    /// after `bench proto cm, context mixing per kind of stream`): in the tables, not in the
    /// charts or in short.
    pub variant: bool,
}

/// A run of a tool with the measured run of the baseline of its own `bench run` in the same
/// mode on the same files, and the values of that `bench run`, which its speed is compared in.
pub struct Row<'a> {
    pub run: &'a Run,
    pub base: Option<(&'a Run, &'a Measured)>,
    pub values: &'a Values,
}

impl<'a> Merged<'a> {
    /// The runs `first` and `more` as one; an error naming the run when one is on another test
    /// set, on another machine or with another split than `first`, when its inputs changed, or
    /// when two runs are of the same day: `values.json` holds only the date, so which of them is
    /// newer is unknown.
    pub fn of(first: &Source<'a>, more: &[Source<'a>]) -> Result<Self, String> {
        let mut sources: Vec<&Source<'a>> = std::iter::once(first).chain(more).collect();
        for source in &sources {
            check(first, source)?;
        }
        sources.sort_by_key(|source| source.values.date.as_str());
        one_per_day(&sources)?;
        let mut tools: Vec<(Tool<'a>, Vec<Row<'a>>)> = Vec::new();
        for source in &sources {
            let values: &'a Values = source.values;
            let bases = baselines(&values.tools);
            for (at, info) in values.tools.iter().enumerate() {
                let rows = values
                    .runs
                    .iter()
                    .filter(|run| run.tool == info.name)
                    .map(|run| Row {
                        run,
                        base: base(&values.runs, &bases, run),
                        values,
                    })
                    .collect();
                let tool = Tool {
                    info,
                    variant: variant(values.tools.get(..at).unwrap_or_default(), info),
                };
                match tools
                    .iter_mut()
                    .find(|(known, _)| known.info.name == info.name)
                {
                    Some(known) => *known = (tool, rows),
                    None => tools.push((tool, rows)),
                }
            }
        }
        let dates: Vec<&'a str> = sources.iter().map(|s| s.values.date.as_str()).collect();
        let mut names: Vec<&'a str> = Vec::new();
        for source in &sources {
            let values: &'a Values = source.values;
            let name = baselines(&values.tools).first().map(|&(_, name)| name);
            let new = name.filter(|name| !names.contains(name));
            names.extend(new);
        }
        let (tools, rows): (Vec<Tool<'a>>, Vec<Vec<Row<'a>>>) = tools.into_iter().unzip();
        Ok(Self {
            testset: &first.values.testset,
            dates,
            machine: &first.values.machine,
            split: &first.values.split,
            dirs: sources.iter().map(|source| source.dir).collect(),
            baselines: names,
            tools,
            rows: rows.into_iter().flatten().collect(),
        })
    }

    /// The tool named so, if there is one.
    fn tool(&self, name: &str) -> Option<&Tool<'a>> {
        self.tools.iter().find(|tool| tool.info.name == name)
    }

    /// Whether the tool named so is a prototype of agentar.
    pub fn prototype(&self, name: &str) -> bool {
        self.tool(name).is_some_and(|tool| is_prototype(tool.info))
    }

    /// Whether the tool named so is a variant of a prototype (see [`Tool::variant`]).
    pub fn variant(&self, name: &str) -> bool {
        self.tool(name).is_some_and(|tool| tool.variant)
    }
}

/// The runs of `sources` grouped by test set, each group merged ([`Merged::of`]); the test sets
/// in the order their first run is given in. An error as [`Merged::of`] gives it.
pub fn sets<'a>(sources: &[Source<'a>]) -> Result<Vec<Merged<'a>>, String> {
    let mut groups: Vec<(Source<'a>, Vec<Source<'a>>)> = Vec::new();
    for &source in sources {
        let testset = &source.values.testset;
        match groups
            .iter_mut()
            .find(|(first, _)| &first.values.testset == testset)
        {
            Some((_, more)) => more.push(source),
            None => groups.push((source, Vec::new())),
        }
    }
    groups
        .iter()
        .map(|(first, more)| Merged::of(first, more))
        .collect()
}

/// An error when `other` is on another test set, machine or split than `first`, or when its
/// inputs changed during its run.
fn check(first: &Source, other: &Source) -> Result<(), String> {
    let (a, b) = (first.values, other.values);
    let differs = [
        (a.testset != b.testset, "test set"),
        (a.machine != b.machine, "machine"),
        (a.split != b.split, "split"),
    ]
    .into_iter()
    .find_map(|(differs, what)| differs.then_some(what));
    if let Some(what) = differs {
        return Err(format!(
            "{}: another {what} than {}; only runs on the same test set, machine and split \
             are merged",
            other.dir, first.dir
        ));
    }
    if b.inputs_changed > 0 {
        return Err(format!(
            "{}: {} input files changed during the run, measure again",
            other.dir, b.inputs_changed
        ));
    }
    Ok(())
}

/// An error naming the later of two runs of the same day in `sources`, sorted by date.
fn one_per_day(sources: &[&Source]) -> Result<(), String> {
    let same = sources
        .iter()
        .zip(sources.iter().skip(1))
        .find(|(a, b)| a.values.date == b.values.date);
    if let Some((a, b)) = same {
        return Err(format!(
            "{}: measured on the same day as {} ({}); which run is newer is unknown, so only \
             runs of different days are merged",
            b.dir, a.dir, b.values.date
        ));
    }
    Ok(())
}

/// Whether `tool` is a variant of a prototype listed `before` it in its run (see
/// [`Tool::variant`]).
fn variant(before: &[ToolInfo], tool: &ToolInfo) -> bool {
    let stem = |info: &ToolInfo| info.name.split(',').next().unwrap_or_default().to_owned();
    is_prototype(tool)
        && before.iter().any(|earlier| {
            is_prototype(earlier) && earlier.files == tool.files && stem(earlier) == stem(tool)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Outcome;

    const GOLDEN_VALUES: &str = include_str!("../../../tests/golden/report-values.json");
    const LATER_VALUES: &str = include_str!("../../../tests/golden/report-values-later.json");

    fn values(text: &str) -> Values {
        serde_json::from_str(text).expect("the golden values read")
    }

    fn merged<'a>(first: (&'a Values, &'a str), more: &[(&'a Values, &'a str)]) -> Merged<'a> {
        let source = |(values, dir): (&'a Values, &'a str)| Source { values, dir };
        let more: Vec<Source> = more.iter().copied().map(source).collect();
        Merged::of(&source(first), &more).expect("the runs merge")
    }

    fn error(first: &Values, other: &Values) -> String {
        let source = |values, dir| Source { values, dir };
        Merged::of(&source(first, "a"), &[source(other, "b")])
            .err()
            .unwrap_or_default()
    }

    /// The total bytes of the run of `tool` in `mode`, `None` without numbers.
    fn total(merged: &Merged, tool: &str, tar: bool) -> Option<u64> {
        merged.rows.iter().find_map(|row| match &row.run.outcome {
            Outcome::Measured(numbers)
                if row.run.tool == tool && (row.run.mode == crate::run::Mode::Tar) == tar =>
            {
                Some(numbers.total_bytes)
            }
            _ => None,
        })
    }

    #[test]
    fn one_run_is_itself() {
        let values = values(GOLDEN_VALUES);
        let one = merged((&values, "subset"), &[]);
        assert_eq!(one.dates, ["2026-12-04"]);
        assert_eq!(one.dirs, ["subset"]);
        assert_eq!(one.baselines, ["zstd -19 --long=31"]);
        let names: Vec<&str> = one
            .tools
            .iter()
            .map(|tool| tool.info.name.as_str())
            .collect();
        let listed: Vec<&str> = values.tools.iter().map(|tool| tool.name.as_str()).collect();
        assert_eq!(names, listed);
        assert_eq!(one.rows.len(), values.runs.len());
        assert!(one.tools.iter().all(|tool| !tool.variant));
    }

    #[test]
    fn the_newest_run_wins_whatever_the_order() {
        let (older, newer) = (values(GOLDEN_VALUES), values(LATER_VALUES));
        for merged in [
            merged((&older, "older"), &[(&newer, "newer")]),
            merged((&newer, "newer"), &[(&older, "older")]),
        ] {
            assert_eq!(merged.dates, ["2026-12-04", "2026-12-05"]);
            assert_eq!(merged.dirs, ["older", "newer"]);
            // In both runs: the numbers of the newer one, at the place of the older one.
            assert_eq!(total(&merged, "xz -9e", true), Some(78_000));
            assert_eq!(merged.tools[1].info.name, "xz -9e");
            // Only in the older run.
            assert_eq!(
                total(&merged, "zli --profile serial -l 9", true),
                Some(90_000)
            );
            // Only in the newer run, after the tools of the older one.
            let last = merged.tools.last().map(|tool| tool.info.name.as_str());
            assert_eq!(last, Some("bench proto cm, orders only"));
            assert_eq!(merged.tools.len(), values(GOLDEN_VALUES).tools.len() + 3);
        }
    }

    #[test]
    fn runs_of_the_same_day_are_not_merged_in_any_order() {
        let (older, newer) = (values(GOLDEN_VALUES), values(LATER_VALUES));
        let source = |values, dir| Source { values, dir };
        let refused = |first, more: &[Source]| Merged::of(&first, more).err();
        let reason = |run: &str, other: &str| {
            format!(
                "{run}: measured on the same day as {other} (2026-12-04); which run is newer is \
                 unknown, so only runs of different days are merged"
            )
        };
        assert_eq!(
            refused(source(&older, "a"), &[source(&older, "b")]),
            Some(reason("b", "a"))
        );
        // Not next to each other as given, and with a run of another day between them.
        assert_eq!(
            refused(
                source(&older, "a"),
                &[source(&newer, "later"), source(&older, "b")]
            ),
            Some(reason("b", "a"))
        );
        assert_eq!(
            refused(
                source(&newer, "later"),
                &[source(&older, "b"), source(&older, "a")]
            ),
            Some(reason("a", "b"))
        );
    }

    #[test]
    fn a_variant_is_one_in_the_run_it_comes_from() {
        let main = "bench proto cm, context mixing per kind of stream";
        let variant = "bench proto cm, orders only";
        // An older run with the variant alone, a newer one with the main entry alone.
        let mut older = values(LATER_VALUES);
        "2026-12-03".clone_into(&mut older.date);
        older.tools.retain(|tool| !tool.name.starts_with(main));
        let mut newer = values(LATER_VALUES);
        newer.tools.retain(|tool| tool.name != variant);
        let merged = merged((&older, "older"), &[(&newer, "newer")]);
        let names: Vec<&str> = merged
            .tools
            .iter()
            .map(|tool| tool.info.name.as_str())
            .collect();
        let at = |name: &str| names.iter().position(|&found| found == name);
        assert!(at(variant) < at(main), "{names:?}");
        assert!(!merged.variant(main));
        assert!(!merged.variant(variant));
    }

    #[test]
    fn every_run_is_compared_with_its_own_baseline() {
        let (older, newer) = (values(GOLDEN_VALUES), values(LATER_VALUES));
        let merged = merged((&older, "older"), &[(&newer, "newer")]);
        let base_total = |tool: &str| {
            merged
                .rows
                .iter()
                .find_map(|row| match (&row.run.tool, row.base) {
                    (name, Some((_, numbers))) if name == tool => Some(numbers.total_bytes),
                    _ => None,
                })
        };
        // The newer run has its own zstd; the older one keeps its zstd for its own tools.
        assert_eq!(base_total("xz -9e"), Some(98_000));
        assert_eq!(base_total("zli --profile serial -l 9"), Some(100_000));
        assert_eq!(merged.baselines, ["zstd -19 --long=31"]);
    }

    #[test]
    fn variants_of_a_prototype_are_marked() {
        let (older, newer) = (values(GOLDEN_VALUES), values(LATER_VALUES));
        let merged = merged((&older, "older"), &[(&newer, "newer")]);
        let variants: Vec<&str> = merged
            .tools
            .iter()
            .filter(|tool| tool.variant)
            .map(|tool| tool.info.name.as_str())
            .collect();
        assert_eq!(variants, ["bench proto cm, orders only"]);
        assert!(merged.variant("bench proto cm, orders only"));
        assert!(merged.prototype("bench proto cm, orders only"));
        assert!(!merged.variant("bench proto cm, context mixing per kind of stream"));
        assert!(!merged.variant("unknown"));
        assert!(!merged.prototype("unknown"));
    }

    #[test]
    fn runs_that_differ_are_not_merged() {
        let first = values(GOLDEN_VALUES);
        let reason = |what: &str| {
            format!(
                "b: another {what} than a; only runs on the same test set, machine and split \
                 are merged"
            )
        };
        let mut other = values(GOLDEN_VALUES);
        other.testset = "another".to_owned();
        assert_eq!(error(&first, &other), reason("test set"));
        let mut other = values(GOLDEN_VALUES);
        other.machine.logical_cores = 8;
        assert_eq!(error(&first, &other), reason("machine"));
        let mut other = values(GOLDEN_VALUES);
        other.split.measure_files = 3;
        assert_eq!(error(&first, &other), reason("split"));
        let mut other = values(GOLDEN_VALUES);
        other.inputs_changed = 2;
        assert_eq!(
            error(&first, &other),
            "b: 2 input files changed during the run, measure again"
        );
        // The first run itself is checked too.
        let source = |values, dir| Source { values, dir };
        let alone = Merged::of(&source(&other, "b"), &[]).err();
        assert_eq!(
            alone.as_deref(),
            Some("b: 2 input files changed during the run, measure again")
        );
    }

    #[test]
    fn runs_without_a_baseline_name_none() {
        let mut values = values(GOLDEN_VALUES);
        values.tools.clear();
        let merged = merged((&values, "subset"), &[]);
        assert_eq!(merged.baselines, [] as [&str; 0]);
        assert_eq!(merged.tools.len(), 0);
        assert_eq!(merged.rows.len(), 0);
    }

    #[test]
    fn runs_are_grouped_by_test_set_in_the_order_given() {
        let (older, newer) = (values(GOLDEN_VALUES), values(LATER_VALUES));
        let mut other = values(GOLDEN_VALUES);
        other.testset = "another".to_owned();
        other.machine.logical_cores = 8;
        let source = |values, dir| Source { values, dir };
        let found = sets(&[
            source(&other, "other"),
            source(&newer, "newer"),
            source(&older, "older"),
        ])
        .expect("the runs merge");
        let named: Vec<(&str, Vec<&str>)> = found
            .iter()
            .map(|set| (set.testset, set.dirs.clone()))
            .collect();
        assert_eq!(
            named,
            [
                ("another", vec!["other"]),
                ("invented", vec!["older", "newer"])
            ]
        );
        // Every row keeps the values of its own run.
        let first = found.first().and_then(|set| set.rows.first());
        assert!(first.is_some_and(|row| row.values.testset == "another"));
        // A run that does not merge with the runs of its test set is an error.
        let refused = sets(&[source(&older, "a"), source(&older, "b")]).err();
        assert!(refused.is_some_and(|error| error.starts_with("b: measured on the same day")));
        assert!(sets(&[]).is_ok_and(|found| found.is_empty()));
    }
}
