//! The tools `bench run` measures, read from JSON: pure.
//!
//! The built-in list is `bench/tools.json`; `bench run --tools <FILE>` reads another file with
//! the same layout. Later entries (`OpenZL`, `clp-s`, the prototype) are added to the list.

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
/// training samples) and `$DICT` (the dictionary) for training, `$DICT` again for pack and
/// unpack, and `$THREADS`.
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
    /// Writes the dictionary `$DICT` from the samples in `$SAMPLES`, cut from the training
    /// files. Only for tools measured on the measure split.
    #[serde(default)]
    pub train: Option<String>,
    /// Packs `$IN` into `$OUT`.
    pub pack: String,
    /// Unpacks `$IN` into `$OUT`.
    pub unpack: String,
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

/// Reads and checks a list of tools: at least one, names unique, at least one thread, and a
/// tool that trains is measured on the measure split, so it never sees its training files.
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
        if tool.threads == 0 {
            return Err(format!("tool '{}': threads must be at least 1", tool.name));
        }
        if tool.train.is_some() && tool.files != Files::Measure {
            return Err(format!(
                "tool '{}': a tool that trains needs \"files\": \"measure\"",
                tool.name
            ));
        }
    }
    Ok(list.tools)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str, threads: u32, files: &str, train: bool) -> String {
        let train = if train { r#""train": "t", "# } else { "" };
        format!(
            r#"{{"name": "{name}", "version": "v", "threads": {threads}, "files": "{files}",
                {train}"pack": "p", "unpack": "u"}}"#
        )
    }

    fn list(tools: &[String]) -> String {
        format!(r#"{{"tools": [{}]}}"#, tools.join(","))
    }

    #[test]
    fn the_built_in_list_is_valid() {
        let tools = parse(BUILT_IN).expect("valid");
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "zstd -19 --long=31",
                "xz -9e",
                "zstd -19 --long=31 (measure split)",
                "zstd -19 --long=31 -D 110 KiB",
                "zstd -19 --long=31 -D 1 MiB",
            ]
        );
        assert!(tools.iter().all(|tool| tool.threads == 1));
    }

    #[test]
    fn a_valid_list_is_read() {
        let tools = parse(&list(&[
            tool("a", 1, "all", false),
            tool("b", 4, "measure", true),
        ]))
        .expect("valid");
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0].files.name(), "all");
        assert_eq!(tools[1].files.name(), "measure");
        assert_eq!(tools[1].train.as_deref(), Some("t"));
        assert_eq!(tools[1].threads, 4);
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
        ];
        for (text, message) in cases {
            assert_eq!(parse(&text).expect_err(message), message);
        }
        let unknown = parse(r#"{"tools": [], "other": 1}"#).expect_err("unknown field");
        assert!(unknown.contains("unknown field `other`"), "{unknown}");
    }
}
