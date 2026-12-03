//! Output of `inventory`: a Markdown table or JSON with numbers and source names only.

use serde::Serialize;

use super::count::Stats;

/// Label of the row that sums up all sources in the table.
const TOTAL: &str = "**total**";
const HEADER: [&str; 6] = [
    "source",
    "files",
    "lines",
    "bytes",
    "line bytes median",
    "line bytes p99",
];

/// The numbers of one source or of the total.
#[derive(Debug, Serialize)]
struct Summary {
    files: u64,
    lines: u64,
    bytes: u64,
    line_bytes_median: Option<u64>,
    line_bytes_p99: Option<u64>,
}

impl From<&Stats> for Summary {
    fn from(stats: &Stats) -> Self {
        Self {
            files: stats.files,
            lines: stats.lines,
            bytes: stats.bytes,
            line_bytes_median: stats.line_length_percentile(50),
            line_bytes_p99: stats.line_length_percentile(99),
        }
    }
}

/// A Markdown table, one row per source and a last row for the total, padded so that it also
/// reads well in a terminal. A percentile without lines is `-`.
pub fn table(sources: &[(String, Stats)], total: &Stats) -> String {
    let header = HEADER.map(str::to_owned);
    let body: Vec<[String; 6]> = sources
        .iter()
        .map(|(name, stats)| row(cell(name), stats))
        .chain(std::iter::once(row(TOTAL.to_owned(), total)))
        .collect();
    let mut widths = [0; 6];
    for cells in std::iter::once(&header).chain(&body) {
        for (width, cell) in widths.iter_mut().zip(cells) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let dashes = |width: usize| "-".repeat(width.saturating_sub(1));
    let mut align = widths.map(|width| format!("{}:", dashes(width)));
    align[0] = format!(":{}", dashes(widths[0]));
    let mut out = line(&header, &widths);
    out.push_str(&line(&align, &widths));
    for cells in &body {
        out.push_str(&line(cells, &widths));
    }
    out
}

fn row(label: String, stats: &Stats) -> [String; 6] {
    let summary = Summary::from(stats);
    let optional = |value: Option<u64>| value.map_or_else(|| "-".to_owned(), |v| v.to_string());
    [
        label,
        summary.files.to_string(),
        summary.lines.to_string(),
        summary.bytes.to_string(),
        optional(summary.line_bytes_median),
        optional(summary.line_bytes_p99),
    ]
}

/// One table line: the first column aligned left, the numbers aligned right.
fn line(cells: &[String; 6], widths: &[usize; 6]) -> String {
    let numbers: Vec<String> = cells
        .iter()
        .zip(widths)
        .skip(1)
        .map(|(cell, &width)| format!("{cell:>width$}"))
        .collect();
    let (source, width) = (&cells[0], widths[0]);
    format!("| {source:<width$} | {} |\n", numbers.join(" | "))
}

/// A source name as a table cell: `|` and control characters escaped, so a directory name
/// cannot break the table.
fn cell(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '|' => out.push_str("\\|"),
            c if c.is_control() => out.extend(c.escape_default()),
            c => out.push(c),
        }
    }
    out
}

/// Pretty-printed JSON: `{"sources": [{"source": …, numbers…}, …], "total": {numbers…}}`.
/// A percentile without lines is `null`.
pub fn json(sources: &[(String, Stats)], total: &Stats) -> serde_json::Result<String> {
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
            .map(|(name, stats)| Source {
                source: name,
                summary: stats.into(),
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
    use proptest::prelude::*;

    use super::*;

    fn stats(bytes: &[u8]) -> Stats {
        let mut stats = Stats::default();
        stats
            .add_file(&mut &bytes[..])
            .expect("a byte slice reads without error");
        stats
    }

    #[test]
    fn table_pads_columns_and_escapes_source_names() {
        let sources = [
            ("a|b\n".to_owned(), stats(b"x\nyyy\n")),
            ("empty".to_owned(), Stats::default()),
        ];
        let mut total = Stats::default();
        for (_, stats) in &sources {
            total.merge(stats);
        }
        let expected = "\
| source    | files | lines | bytes | line bytes median | line bytes p99 |
| :-------- | ----: | ----: | ----: | ----------------: | -------------: |
| a\\|b\\n    |     1 |     2 |     6 |                 1 |              3 |
| empty     |     0 |     0 |     0 |                 - |              - |
| **total** |     1 |     2 |     6 |                 1 |              3 |
";
        assert_eq!(table(&sources, &total), expected);
    }

    #[test]
    fn json_has_null_percentiles_without_lines() {
        let sources = [("s".to_owned(), Stats::default())];
        let expected = r#"{
  "sources": [
    {
      "source": "s",
      "files": 0,
      "lines": 0,
      "bytes": 0,
      "line_bytes_median": null,
      "line_bytes_p99": null
    }
  ],
  "total": {
    "files": 0,
    "lines": 0,
    "bytes": 0,
    "line_bytes_median": null,
    "line_bytes_p99": null
  }
}
"#;
        let json = json(&sources, &Stats::default()).expect("numbers and strings serialize");
        assert_eq!(json, expected);
    }

    /// The numbers of `stats` as `json` writes them.
    fn summary(stats: &Stats) -> serde_json::Value {
        serde_json::json!({
            "files": stats.files,
            "lines": stats.lines,
            "bytes": stats.bytes,
            "line_bytes_median": stats.line_length_percentile(50),
            "line_bytes_p99": stats.line_length_percentile(99),
        })
    }

    /// A source: a name of any characters and one file, about half of its bytes newlines.
    fn source() -> impl Strategy<Value = (String, Vec<u8>)> {
        let byte = prop_oneof![Just(b'\n'), any::<u8>()];
        (any::<String>(), prop::collection::vec(byte, 0..60))
    }

    proptest! {
        /// Round trip: source names of any characters (quotes, backslashes, control
        /// characters, any Unicode) and every number come back when the JSON is read again.
        #[test]
        fn json_reads_back_names_and_numbers(
            files in prop::collection::vec(source(), 0..5),
        ) {
            let sources: Vec<(String, Stats)> =
                files.iter().map(|(name, bytes)| (name.clone(), stats(bytes))).collect();
            let mut total = Stats::default();
            for (_, stats) in &sources {
                total.merge(stats);
            }

            let json = json(&sources, &total).expect("numbers and strings serialize");
            let read: serde_json::Value = serde_json::from_str(&json).expect("the output is JSON");
            let expected: Vec<serde_json::Value> = sources
                .iter()
                .map(|(name, stats)| {
                    let mut source = summary(stats);
                    source["source"] = name.as_str().into();
                    source
                })
                .collect();
            let expected = serde_json::json!({ "sources": expected, "total": summary(&total) });
            prop_assert_eq!(read, expected);
        }
    }
}
