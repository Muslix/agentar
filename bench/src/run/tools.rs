//! The tools `bench run` measures, read from JSON: pure.
//!
//! The built-in list is `bench/tools.json`; `bench run --tools <FILE>` reads another file with
//! the same layout. The last entries are the field-stream prototype, `bench proto pack`.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// The built-in tools, `bench/tools.json`.
pub const BUILT_IN: &str = include_str!("../../tools.json");

/// The file of the list: `{"tools": [...]}`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    tools: Vec<Tool>,
}

/// One tool: shell commands run with `sh -c`. The paths and values they need are in
/// environment variables: `$IN` and `$OUT` for pack and unpack, `$SAMPLES` (a directory of
/// training samples) and `$DICT` (the dictionary) for training, `$DICT` again for pack,
/// unpack and search, `$IN` (the packed output) for search, and `$THREADS`. A pack may write
/// its packed bytes per kind of stream to `$STREAMS`, as `bench proto pack --streams` does.
/// The commands of the mode appended find the archive directory in `$ARCHIVE` (see
/// [`Archive`]).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// Shown in the results; unique in the list.
    pub name: String,
    /// Prints the version of the tool; the first line that is not empty is kept.
    pub version: String,
    /// Threads the tool is told to use, as `$THREADS`.
    pub threads: u32,
    /// The files the tool is measured on.
    pub files: Files,
    /// How the files go to the tool; when the list names none, every mode its commands allow
    /// (see [`Tool::modes`]).
    #[serde(default)]
    pub modes: Option<Vec<Mode>>,
    /// Writes the dictionary `$DICT` from the samples in `$SAMPLES`, cut from the training
    /// files. Only for tools measured on the measure split.
    #[serde(default)]
    pub train: Option<String>,
    /// Packs `$IN` into `$OUT`: the modes tar and per-file.
    #[serde(default)]
    pub pack: Option<String>,
    /// Unpacks `$IN` into `$OUT`.
    #[serde(default)]
    pub unpack: Option<String>,
    /// Searches the packed `$IN` for the fixed pattern without unpacking it to a file.
    #[serde(default)]
    pub search: Option<String>,
    /// Appends the file `$IN` to the archive `$ARCHIVE`, under the name `$NAME`, its path below
    /// the directory `$ROOT`: the mode appended.
    #[serde(default)]
    pub append: Option<String>,
    /// Unpacks every file of `$ARCHIVE` into the directory `$OUT`, each under its name.
    #[serde(default)]
    pub unpack_archive: Option<String>,
    /// Writes the file named `$NAME` of `$ARCHIVE` to `$OUT` and the number of bytes it read to
    /// `$READ`.
    #[serde(default)]
    pub fetch: Option<String>,
    /// Searches `$ARCHIVE` for the fixed pattern and writes the number of matches to `$OUT`.
    #[serde(default)]
    pub search_archive: Option<String>,
}

/// The commands of the mode appended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Archive<'a> {
    pub append: &'a str,
    pub unpack: &'a str,
    pub fetch: &'a str,
    pub search: &'a str,
}

impl Tool {
    /// The modes the tool runs in: those of the list, or else tar and per-file when it names
    /// pack and unpack, and appended when it names the commands of the archive.
    pub fn modes(&self) -> Vec<Mode> {
        if let Some(modes) = &self.modes {
            return modes.clone();
        }
        let packs = self.pack.is_some() && self.unpack.is_some();
        Mode::ALL
            .into_iter()
            .filter(|&mode| match mode {
                Mode::Tar | Mode::PerFile => packs,
                Mode::Appended => self.archive().is_some(),
            })
            .collect()
    }

    /// The commands of the mode appended, when the tool names all four.
    pub fn archive(&self) -> Option<Archive<'_>> {
        Some(Archive {
            append: self.append.as_deref()?,
            unpack: self.unpack_archive.as_deref()?,
            fetch: self.fetch.as_deref()?,
            search: self.search_archive.as_deref()?,
        })
    }
}

/// Which files of the test set a tool is measured on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Files {
    /// Every file.
    All,
    /// The 20 % of the files that are not used for training.
    Measure,
}

impl Files {
    /// The name as written in the list.
    pub fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Measure => "measure",
        }
    }
}

/// How the files go to a tool: as one tar archive, one call per file, or appended one by one
/// to an archive that is then unpacked, fetched from and searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Tar,
    PerFile,
    Appended,
}

impl Mode {
    /// Every mode, in the order they run.
    pub const ALL: [Self; 3] = [Self::Tar, Self::PerFile, Self::Appended];

    /// The two modes of a tool that packs and unpacks, in the order they run.
    pub fn both() -> Vec<Self> {
        vec![Self::Tar, Self::PerFile]
    }

    /// The name as written in the list.
    pub fn name(self) -> &'static str {
        match self {
            Self::Tar => "tar",
            Self::PerFile => "per-file",
            Self::Appended => "appended",
        }
    }
}

/// Reads and checks a list of tools: at least one, names unique, at least one thread, at
/// least one mode and none twice, the commands of each mode named, and a tool that trains is
/// measured on the measure split, so it never sees its training files.
pub fn parse(text: &str) -> Result<Vec<Tool>, String> {
    let list: List = serde_json::from_str(text).map_err(|err| err.to_string())?;
    if list.tools.is_empty() {
        return Err("the list names no tool".to_owned());
    }
    let mut names = BTreeSet::new();
    for tool in &list.tools {
        if !names.insert(tool.name.as_str()) {
            return Err(format!("tool '{}' is listed twice", tool.name));
        }
        check(tool).map_err(|why| format!("tool '{}': {why}", tool.name))?;
    }
    Ok(list.tools)
}

/// What is wrong with one tool of the list, if anything.
fn check(tool: &Tool) -> Result<(), String> {
    if tool.threads == 0 {
        return Err("threads must be at least 1".to_owned());
    }
    if tool.pack.is_some() != tool.unpack.is_some() {
        return Err("pack and unpack go together".to_owned());
    }
    let archive = [
        &tool.append,
        &tool.unpack_archive,
        &tool.fetch,
        &tool.search_archive,
    ];
    let named = archive.iter().filter(|command| command.is_some()).count();
    if named != 0 && named != archive.len() {
        return Err(format!("{ARCHIVE_COMMANDS} go together"));
    }
    let modes = tool.modes();
    if modes.is_empty() {
        return Err(if tool.modes.is_some() {
            "modes must name a mode".to_owned()
        } else {
            format!("needs pack and unpack, or {ARCHIVE_COMMANDS}")
        });
    }
    for mode in Mode::ALL {
        if modes.iter().filter(|&&listed| listed == mode).count() > 1 {
            return Err(format!("mode '{}' is listed twice", mode.name()));
        }
    }
    if let Some(mode) = modes.into_iter().find(|&mode| match mode {
        Mode::Tar | Mode::PerFile => tool.pack.is_none(),
        Mode::Appended => tool.archive().is_none(),
    }) {
        let needs = match mode {
            Mode::Appended => ARCHIVE_COMMANDS,
            Mode::Tar | Mode::PerFile => "pack and unpack",
        };
        return Err(format!("mode '{}' needs {needs}", mode.name()));
    }
    if tool.train.is_some() && tool.files != Files::Measure {
        return Err("a tool that trains needs \"files\": \"measure\"".to_owned());
    }
    Ok(())
}

/// The fields of the commands of the mode appended.
const ARCHIVE_COMMANDS: &str = "append, unpack_archive, fetch and search_archive";

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str, threads: u32, files: &str, train: bool) -> String {
        with_modes(name, threads, files, train, "")
    }

    /// A tool with the field `modes` as given, left out when empty.
    fn with_modes(name: &str, threads: u32, files: &str, train: bool, modes: &str) -> String {
        let train = if train { r#""train": "t", "# } else { "" };
        let modes = if modes.is_empty() {
            String::new()
        } else {
            format!(r#""modes": {modes}, "#)
        };
        format!(
            r#"{{"name": "{name}", "version": "v", "threads": {threads}, "files": "{files}",
                {train}{modes}"pack": "p", "unpack": "u"}}"#
        )
    }

    /// A tool with the commands of the mode appended, the field `modes` as given (left out
    /// when empty) and `more` fields.
    fn archive(name: &str, modes: &str, more: &str) -> String {
        let modes = if modes.is_empty() {
            String::new()
        } else {
            format!(r#""modes": {modes}, "#)
        };
        format!(
            r#"{{"name": "{name}", "version": "v", "threads": 1, "files": "all", {modes}{more}
                "append": "a", "unpack_archive": "ua", "fetch": "f", "search_archive": "s"}}"#
        )
    }

    fn list(tools: &[String]) -> String {
        format!(r#"{{"tools": [{}]}}"#, tools.join(","))
    }

    /// On the subset the built-in list takes longer than one measurement run of an hour, so it
    /// is measured as two lists (ADR 0033): the tools of the bar, and the prototypes with the
    /// zstd baselines. Together they are the built-in list, entry for entry.
    #[test]
    fn the_two_lists_of_the_subset_are_the_built_in_list() {
        let built_in = parse(BUILT_IN).expect("valid");
        let bar = parse(include_str!("../../../results/tools-built-in-bar.json")).expect("valid");
        let prototypes = parse(include_str!(
            "../../../results/tools-built-in-prototypes.json"
        ))
        .expect("valid");
        for tool in bar.iter().chain(&prototypes) {
            assert!(built_in.contains(tool), "{}", tool.name);
        }
        for tool in &built_in {
            assert!(
                bar.contains(tool) || prototypes.contains(tool),
                "{}",
                tool.name
            );
        }
        assert!(bar.iter().all(|tool| !tool.name.starts_with("bench proto")));
        assert!(
            prototypes
                .iter()
                .skip(2)
                .all(|tool| tool.name.starts_with("bench proto"))
        );
    }

    /// The lists of the measurement on `public-agents-screens`: each run fits its time limit,
    /// so every list names few tools and mostly one mode. Each starts with the baseline, takes
    /// its entries unchanged from the built-in list but for their modes, and together they
    /// measure every prototype, zstd, `zli` and clp-s in every mode of the built-in list.
    #[test]
    fn the_lists_of_the_screens_set_cover_the_prototypes_and_the_bar() {
        let built_in = parse(BUILT_IN).expect("valid");
        let lists = [
            include_str!("../../../results/tools-public-agents-screens-tar.json"),
            include_str!("../../../results/tools-public-agents-screens-per-file.json"),
            include_str!("../../../results/tools-public-agents-screens-deltas-tar.json"),
            include_str!("../../../results/tools-public-agents-screens-deltas-per-file.json"),
            include_str!("../../../results/tools-public-agents-screens-clp-s.json"),
            include_str!("../../../results/tools-public-agents-screens-lz-tar.json"),
            include_str!("../../../results/tools-public-agents-screens-lz-per-file.json"),
            include_str!("../../../results/tools-public-agents-screens-cm-tar.json"),
            include_str!("../../../results/tools-public-agents-screens-cm-per-file.json"),
        ];
        let mut measured: Vec<(String, Mode)> = Vec::new();
        for list in lists {
            let tools = parse(list).expect("valid");
            assert_eq!(tools[0].name, built_in[0].name);
            for tool in tools {
                let listed = built_in.iter().find(|entry| entry.name == tool.name);
                let listed = listed.expect(&tool.name);
                assert_eq!(
                    Tool {
                        modes: listed.modes.clone(),
                        ..tool.clone()
                    },
                    *listed
                );
                for mode in tool.modes() {
                    assert!(listed.modes().contains(&mode), "{}", tool.name);
                    measured.push((tool.name.clone(), mode));
                }
            }
        }
        let wanted = [
            "zstd -19 --long=31",
            "zstd -19 --long=31 (measure split)",
            "zli --profile serial -l 9",
            "zli --profile lz (trained)",
            "clp-s --compression-level 19",
            "bench proto, zstd -19 per stream",
            "bench proto deltas, zstd -19 per stream",
            "bench proto lz, best of zstd, LZMA2, brotli per stream",
            "bench proto cm, context mixing per kind of stream",
        ];
        for name in wanted {
            let tool = built_in.iter().find(|tool| tool.name == name).expect(name);
            for mode in &tool.modes() {
                assert!(measured.contains(&(name.to_owned(), *mode)), "{name}");
            }
        }
    }

    /// The lists of the images of the screens set (ADR 0039) start with the baseline as the
    /// built-in list has it, and measure the image tools one file at a time: they take one
    /// image, not a tar archive.
    #[test]
    fn the_lists_of_the_images_start_with_the_baseline_and_repack_per_file() {
        let built_in = parse(BUILT_IN).expect("valid");
        let lists = [
            (
                include_str!("../../../results/tools-public-agents-screens-png.json"),
                vec!["preflate-container"],
            ),
            (
                include_str!("../../../results/tools-public-agents-screens-jpeg.json"),
                vec![
                    "lepton_jpeg_util",
                    "cjxl --lossless_jpeg=1",
                    "preflate-container",
                ],
            ),
        ];
        for (list, repackers) in lists {
            let tools = parse(list).expect("valid");
            let (baseline, rest) = tools.split_first().expect("a baseline");
            assert_eq!(*baseline, built_in[0]);
            let names: Vec<&str> = rest.iter().map(|tool| tool.name.as_str()).collect();
            assert_eq!(names, repackers);
            assert!(rest.iter().all(|tool| tool.modes() == [Mode::PerFile]));
        }
    }

    /// The list of the speed points on the subset (LP-70, LP-72, LP-77, LP-94): zstd at levels
    /// 19, 3 and 9, bsc and prototype 1, each entry as the built-in list has it, the baseline
    /// first; then prototype 1 with its streams at zstd levels 3 and 9, as its entry with
    /// `--level`; then prototype 1 with the line numbers of file views taken out, at levels 19
    /// and 9; then prototype 1 at level 9 with its store coded by bsc, without and with them.
    #[test]
    fn the_speed_list_takes_its_entries_from_the_built_in_list() {
        let built_in = parse(BUILT_IN).expect("valid");
        let speed = parse(include_str!(
            "../../../results/tools-public-agents-subset-speed.json"
        ))
        .expect("valid");
        let names: Vec<&str> = speed.iter().map(|tool| tool.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "zstd -19 --long=31",
                "zstd -3 --long=31",
                "zstd -9 --long=31",
                "bsc -b1024 -e2",
                "bench proto, zstd -19 per stream",
                "bench proto, zstd -3 per stream",
                "bench proto, zstd -9 per stream",
                "bench proto, zstd -19 per stream, line numbers out",
                "bench proto, zstd -9 per stream, line numbers out",
                "bench proto, zstd -9 per stream, store bsc",
                "bench proto, zstd -9 per stream, line numbers out, store bsc",
            ]
        );
        let (listed, levels) = speed.split_at(5);
        for tool in listed {
            assert!(built_in.contains(tool), "{}", tool.name);
        }
        let prototype = &listed[4];
        let (lines, bsc) = (" --transforms line-numbers", " --store-coder bsc");
        let options = [
            ("-3", " --level 3", ""),
            ("-9", " --level 9", ""),
            ("-19", "", lines),
            ("-9", " --level 9", lines),
            ("-9", " --level 9", bsc),
            ("-9", " --level 9", &format!("{lines}{bsc}")),
        ];
        for (tool, (level, set, more)) in levels.iter().zip(&options) {
            let mut expected = prototype.clone();
            let out = if more.contains(lines) {
                ", line numbers out"
            } else {
                ""
            };
            let store = if more.contains(bsc) {
                ", store bsc"
            } else {
                ""
            };
            expected.name = format!("bench proto, zstd {level} per stream{out}{store}");
            expected.pack = prototype.pack.as_ref().map(|pack| {
                pack.replace(
                    "--prototype fields-zstd ",
                    &format!("--prototype fields-zstd{set}{more} "),
                )
            });
            assert_ne!(expected.pack, prototype.pack);
            assert_eq!(*tool, expected);
        }
        assert_eq!(levels.len(), options.len());
    }

    #[test]
    fn the_built_in_list_is_valid() {
        let tools = parse(BUILT_IN).expect("valid");
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "zstd -19 --long=31",
                "zstd -3 --long=31",
                "zstd -9 --long=31",
                "xz -9e",
                "brotli -q 11 --large_window=30",
                "bsc -b1024 -e2",
                "7z -m0=PPMd -mx=9",
                "zpaq -m5",
                "zstd -19 --long=31 (measure split)",
                "zstd -19 --long=31 -D 110 KiB",
                "zstd -19 --long=31 -D 1 MiB",
                "zli --profile serial -l 9",
                "zli --profile lz (trained)",
                "clp-s --compression-level 19",
                "bench proto, zstd -19 per stream",
                "bench proto, zstd -19 per stream (measure split)",
                "bench proto, zstd -19 per stream -D 110 KiB",
                "bench proto deltas, zstd -19 per stream",
                "bench proto deltas, zstd -19 per stream (measure split)",
                "bench proto deltas, zstd -19 per stream -D 110 KiB",
                "bench proto lz, best of zstd, LZMA2, brotli per stream",
                "bench proto lz, best of zstd, LZMA2, brotli per stream (measure split)",
                "bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB",
                "bench proto cm, context mixing per kind of stream",
                "bench proto archive, zstd -19 per stream",
                "bench proto archive, zstd -9 per stream",
            ]
        );
        assert!(tools.iter().all(|tool| tool.threads == 1));
        let searched: Vec<&str> = tools
            .iter()
            .filter(|tool| tool.search.is_some())
            .map(|tool| tool.name.as_str())
            .collect();
        assert_eq!(
            searched,
            ["zstd -19 --long=31", "clp-s --compression-level 19"]
        );
        // clp-s writes the records of all files into one file, so it runs file by file only.
        let clp = tools.get(13).expect("clp-s");
        assert_eq!(clp.modes(), [Mode::PerFile]);
        assert_eq!(tools[0].modes(), Mode::both());
    }

    #[test]
    fn a_valid_list_is_read() {
        let tools = parse(&list(&[
            tool("a", 1, "all", false),
            tool("b", 4, "measure", true),
            with_modes("c", 1, "all", false, r#"["per-file", "tar"]"#),
        ]))
        .expect("valid");
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[2].modes(), [Mode::PerFile, Mode::Tar]);
        assert_eq!(tools[2].modes()[1].name(), "tar");
        assert_eq!(tools[0].search, None);
        assert_eq!(tools[0].files.name(), "all");
        assert_eq!(tools[1].files.name(), "measure");
        assert_eq!(tools[1].train.as_deref(), Some("t"));
        assert_eq!(tools[1].threads, 4);
    }

    /// The list of the archive scenario on the subset (LP-83): the baseline, then prototype 1
    /// appended at zstd levels 19 and 9, each entry unchanged from the built-in list.
    #[test]
    fn the_appended_list_of_the_subset_takes_its_entries_from_the_built_in_list() {
        let built_in = parse(BUILT_IN).expect("valid");
        let list = parse(include_str!(
            "../../../results/tools-public-agents-subset-appended.json"
        ))
        .expect("valid");
        let names: Vec<&str> = list.iter().map(|tool| tool.name.as_str()).collect();
        let expected = [
            "zstd -19 --long=31",
            "bench proto archive, zstd -19 per stream",
            "bench proto archive, zstd -9 per stream",
        ];
        assert_eq!(names, expected);
        for tool in &list {
            assert!(built_in.contains(tool), "{}", tool.name);
        }
    }

    /// Prototype 1 appended to an archive at zstd levels 19 and 9 (LP-82): the mode appended
    /// only, with the commands of `bench proto` for it, in the list of the prototypes.
    #[test]
    fn the_built_in_list_appends_prototype_1_at_levels_19_and_9() {
        let tools = parse(BUILT_IN).expect("valid");
        let prototypes = parse(include_str!(
            "../../../results/tools-built-in-prototypes.json"
        ))
        .expect("valid");
        let appending: Vec<&Tool> = tools.iter().filter(|tool| tool.append.is_some()).collect();
        assert_eq!(appending.len(), 2);
        for (tool, level) in appending.into_iter().zip(["", " --level 9"]) {
            assert!(prototypes.contains(tool), "{}", tool.name);
            assert_eq!(tool.modes(), [Mode::Appended]);
            assert_eq!((&tool.pack, &tool.search), (&None, &None));
            let archive = tool.archive().expect("all four commands");
            let append = format!(
                "cd \"$ROOT\" && bench proto append --prototype fields-zstd{level} \"$ARCHIVE\" \
                 \"$NAME\""
            );
            assert_eq!(archive.append, append);
            assert_eq!(
                archive.unpack,
                "bench proto unpack-archive \"$ARCHIVE\" \"$OUT\""
            );
            assert_eq!(
                archive.fetch,
                "bench proto fetch --read \"$READ\" \"$ARCHIVE\" \"$NAME\" \"$OUT\""
            );
            assert_eq!(
                archive.search,
                "bench proto search --count \"$OUT\" \"$ARCHIVE\" error"
            );
        }
    }

    #[test]
    fn the_modes_follow_the_commands() {
        let pack = r#""pack": "p", "unpack": "u", "#;
        let tools = parse(&list(&[
            archive("a", "", ""),
            archive("b", "", pack),
            archive("c", r#"["appended", "tar"]"#, pack),
        ]))
        .expect("valid");
        assert_eq!(tools[0].modes(), [Mode::Appended]);
        assert_eq!(tools[1].modes(), Mode::ALL);
        assert_eq!(tools[2].modes(), [Mode::Appended, Mode::Tar]);
        assert_eq!(Mode::Appended.name(), "appended");
        let commands = Archive {
            append: "a",
            unpack: "ua",
            fetch: "f",
            search: "s",
        };
        assert_eq!(tools[0].archive(), Some(commands));
        let plain = parse(&list(&[tool("d", 1, "all", false)])).expect("valid");
        assert_eq!(plain[0].archive(), None);
    }

    #[test]
    fn mistakes_in_the_commands_are_named() {
        let cases = [
            (
                r#"{"name": "a", "version": "v", "threads": 1, "files": "all", "pack": "p"}"#
                    .to_owned(),
                "tool 'a': pack and unpack go together",
            ),
            (
                r#"{"name": "a", "version": "v", "threads": 1, "files": "all", "pack": "p",
                    "unpack": "u", "append": "a"}"#
                    .to_owned(),
                "tool 'a': append, unpack_archive, fetch and search_archive go together",
            ),
            (
                r#"{"name": "a", "version": "v", "threads": 1, "files": "all"}"#.to_owned(),
                "tool 'a': needs pack and unpack, or append, unpack_archive, fetch and \
                 search_archive",
            ),
            (
                archive("a", r#"["tar"]"#, ""),
                "tool 'a': mode 'tar' needs pack and unpack",
            ),
            (
                with_modes("a", 1, "all", false, r#"["appended"]"#),
                "tool 'a': mode 'appended' needs append, unpack_archive, fetch and search_archive",
            ),
            (
                archive("a", r#"["appended", "appended"]"#, ""),
                "tool 'a': mode 'appended' is listed twice",
            ),
        ];
        for (tool, message) in cases {
            assert_eq!(parse(&list(&[tool])).expect_err(message), message);
        }
    }

    #[test]
    fn mistakes_are_named() {
        let cases = [
            (list(&[]), "the list names no tool"),
            (
                list(&[tool("a", 1, "all", false), tool("a", 1, "all", false)]),
                "tool 'a' is listed twice",
            ),
            (
                list(&[tool("a", 0, "all", false)]),
                "tool 'a': threads must be at least 1",
            ),
            (
                list(&[tool("a", 1, "all", true)]),
                "tool 'a': a tool that trains needs \"files\": \"measure\"",
            ),
            (
                list(&[with_modes("a", 1, "all", false, "[]")]),
                "tool 'a': modes must name a mode",
            ),
            (
                list(&[with_modes(
                    "a",
                    1,
                    "all",
                    false,
                    r#"["tar", "per-file", "tar"]"#,
                )]),
                "tool 'a': mode 'tar' is listed twice",
            ),
        ];
        for (text, message) in cases {
            assert_eq!(parse(&text).expect_err(message), message);
        }
        let unknown = parse(r#"{"tools": [], "other": 1}"#).expect_err("unknown field");
        assert!(unknown.contains("unknown field `other`"), "{unknown}");
    }
}
