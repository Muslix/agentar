//! Output of `analyze`: a Markdown table with percentages, or JSON with byte counts. Numbers
//! and source names only.

use serde::Serialize;

use super::classify::{Class, Counts};
use crate::images::Found;
use crate::table::{self, percent};

/// Label of the column that sums up all sources.
const TOTAL: &str = "total";

impl Class {
    /// The row label in the table.
    fn label(self) -> &'static str {
        match self {
            Self::Syntax => "keys and syntax",
            Self::RepeatedSameFile => "long strings seen before in the same file",
            Self::RepeatedOtherFile => "long strings seen before in another file",
            Self::Base64 => "base64",
            Self::ToolOutput => "tool outputs",
            Self::Timestamp => "timestamps",
            Self::Uuid => "UUIDs",
            Self::Other => "other values",
            Self::NotJson => "lines not JSON",
        }
    }
}

/// A Markdown table: one row per class with its share of the bytes in each source and in
/// total, then rows with the bytes, line counts, base64 images and opaque base64. A share of a
/// source without bytes is `-`.
pub fn table(sources: &[(String, Counts)], total: &Counts) -> String {
    let columns: Vec<&Counts> = sources
        .iter()
        .map(|(_, counts)| counts)
        .chain([total])
        .collect();
    let header: Vec<String> = std::iter::once("class".to_owned())
        .chain(sources.iter().map(|(name, _)| table::cell(name)))
        .chain([TOTAL.to_owned()])
        .collect();
    let row = |label: &str, value: &dyn Fn(&Counts) -> String| -> Vec<String> {
        std::iter::once(label.to_owned())
            .chain(columns.iter().map(|counts| value(counts)))
            .collect()
    };
    let mut rows: Vec<Vec<String>> = Class::ALL
        .iter()
        .map(|&class| {
            row(class.label(), &|counts| {
                percent(counts.bytes(class), counts.total())
            })
        })
        .collect();
    rows.push(row("**bytes**", &|counts| counts.total().to_string()));
    rows.push(row("**files**", &|counts| counts.files.to_string()));
    rows.push(row("**lines**", &|counts| counts.lines.to_string()));
    rows.push(row("**lines not JSON**", &|counts| {
        counts.lines_not_json.to_string()
    }));
    rows.push(row("**lines without a format**", &|counts| {
        counts.lines_without_format.to_string()
    }));
    rows.push(row("**base64 images**", &|counts| {
        counts.images.strings.to_string()
    }));
    rows.push(row("**base64 image bytes**", &|counts| {
        counts.images.bytes.to_string()
    }));
    rows.push(row("**base64 image share**", &|counts| {
        percent(counts.images.bytes, counts.total())
    }));
    rows.push(row("**opaque base64 strings**", &|counts| {
        counts.opaque.strings.to_string()
    }));
    rows.push(row("**opaque base64 bytes**", &|counts| {
        counts.opaque.bytes.to_string()
    }));
    rows.push(row("**opaque base64 share**", &|counts| {
        percent(counts.opaque.bytes, counts.total())
    }));
    table::markdown(&header, &rows)
}

/// The numbers of one source or of the total.
#[derive(Debug, Serialize)]
struct Summary {
    files: u64,
    lines: u64,
    lines_not_json: u64,
    lines_without_format: u64,
    bytes: u64,
    classes: Classes,
    /// Base64 images: their number and bytes, also counted in `classes`.
    base64_images: Found,
    /// Opaque base64 strings: their number and bytes, also counted in `classes`.
    opaque_base64: Found,
}

/// Bytes per class.
#[derive(Debug, Serialize)]
struct Classes {
    keys_and_syntax: u64,
    repeated_same_file: u64,
    repeated_other_file: u64,
    base64: u64,
    tool_outputs: u64,
    timestamps: u64,
    uuids: u64,
    other: u64,
    not_json: u64,
}

impl From<&Counts> for Summary {
    fn from(counts: &Counts) -> Self {
        Self {
            files: counts.files,
            lines: counts.lines,
            lines_not_json: counts.lines_not_json,
            lines_without_format: counts.lines_without_format,
            bytes: counts.total(),
            classes: Classes {
                keys_and_syntax: counts.bytes(Class::Syntax),
                repeated_same_file: counts.bytes(Class::RepeatedSameFile),
                repeated_other_file: counts.bytes(Class::RepeatedOtherFile),
                base64: counts.bytes(Class::Base64),
                tool_outputs: counts.bytes(Class::ToolOutput),
                timestamps: counts.bytes(Class::Timestamp),
                uuids: counts.bytes(Class::Uuid),
                other: counts.bytes(Class::Other),
                not_json: counts.bytes(Class::NotJson),
            },
            base64_images: counts.images,
            opaque_base64: counts.opaque,
        }
    }
}

/// Pretty-printed JSON: `{"sources": [{"source": …, numbers…}, …], "total": {numbers…}}`,
/// bytes per class under `classes`.
pub fn json(sources: &[(String, Counts)], total: &Counts) -> serde_json::Result<String> {
    #[derive(Serialize)]
    struct Source<'a> {
        source: &'a str,
        #[serde(flatten)]
        summary: Summary,
    }
    #[derive(Serialize)]
    struct Report<'a> {
        sources: Vec<Source<'a>>,
        total: Summary,
    }
    let report = Report {
        sources: sources
            .iter()
            .map(|(name, counts)| Source {
                source: name,
                summary: counts.into(),
            })
            .collect(),
        total: total.into(),
    };
    let mut out = serde_json::to_string_pretty(&report)?;
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_without_bytes_has_no_shares() {
        let sources = [("a|b".to_owned(), Counts::default())];
        let table = table(&sources, &Counts::default());
        let rows: Vec<Vec<&str>> = table
            .lines()
            .map(|line| line.split(" | ").map(str::trim).collect())
            .collect();
        assert_eq!(rows[0], ["| class", "a\\|b", "total |"]);
        assert_eq!(rows[2], ["| keys and syntax", "-", "- |"]);
        assert_eq!(rows[10], ["| lines not JSON", "-", "- |"]);
        assert_eq!(rows[11], ["| **bytes**", "0", "0 |"]);
        assert_eq!(rows[15], ["| **lines without a format**", "0", "0 |"]);
        assert_eq!(rows[16], ["| **base64 images**", "0", "0 |"]);
        assert_eq!(rows[18], ["| **base64 image share**", "-", "- |"]);
        assert_eq!(rows[19], ["| **opaque base64 strings**", "0", "0 |"]);
        assert_eq!(rows[21], ["| **opaque base64 share**", "-", "- |"]);
        assert_eq!(rows.len(), 22);
    }
}
