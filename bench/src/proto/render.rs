//! Output of `proto`: a Markdown table or JSON with numbers and source names only.

use serde::Serialize;

use super::streams::Counts;

/// Label of the row that sums up all sources in the table.
const TOTAL: &str = "**total**";
const HEADER: [&str; 25] = [
    "source",
    "files",
    "bit-exact files",
    "lines",
    "fallback lines",
    "value streams",
    "bytes",
    "skeleton bytes",
    "value bytes",
    "fallback bytes",
    "timestamps",
    "uuids",
    "code bytes",
    "code saved bytes",
    "long strings",
    "stored strings",
    "store bytes",
    "base64 strings",
    "base64 bytes",
    "base64 binary bytes",
    "base64 png",
    "base64 jpeg",
    "base64 gif",
    "base64 webp",
    "dedup saved bytes",
];

/// A Markdown table, one row per source and a last row for the total, padded so that it also
/// reads well in a terminal.
pub fn table(sources: &[(String, Counts)], total: &Counts) -> String {
    let header: Vec<String> = HEADER.map(str::to_owned).to_vec();
    let rows: Vec<Vec<String>> = sources
        .iter()
        .map(|(name, counts)| row(cell(name), counts))
        .chain(std::iter::once(row(TOTAL.to_owned(), total)))
        .collect();
    let mut widths: Vec<usize> = header.iter().map(|name| name.chars().count()).collect();
    for cells in &rows {
        for (width, cell) in widths.iter_mut().zip(cells) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let align: Vec<String> = widths
        .iter()
        .enumerate()
        .map(|(column, &width)| {
            let dashes = "-".repeat(width.saturating_sub(1));
            if column == 0 {
                format!(":{dashes}")
            } else {
                format!("{dashes}:")
            }
        })
        .collect();
    let mut out = line(&header, &widths);
    out.push_str(&line(&align, &widths));
    for cells in &rows {
        out.push_str(&line(cells, &widths));
    }
    out
}

fn row(label: String, counts: &Counts) -> Vec<String> {
    let numbers = [
        counts.files,
        counts.files_bit_exact,
        counts.lines,
        counts.fallback_lines,
        counts.value_streams,
        counts.bytes,
        counts.skeleton_bytes,
        counts.value_bytes,
        counts.fallback_bytes,
        counts.timestamps,
        counts.uuids,
        counts.code_bytes,
        counts.code_saved_bytes,
        counts.long_strings,
        counts.stored_strings,
        counts.store_bytes,
        counts.base64_strings,
        counts.base64_bytes,
        counts.base64_binary_bytes,
        counts.base64_png,
        counts.base64_jpeg,
        counts.base64_gif,
        counts.base64_webp,
    ];
    std::iter::once(label)
        .chain(numbers.iter().map(u64::to_string))
        .chain(std::iter::once(counts.dedup_saved_bytes.to_string()))
        .collect()
}

/// One table line: the first column aligned left, the numbers aligned right.
fn line(cells: &[String], widths: &[usize]) -> String {
    let padded: Vec<String> = cells
        .iter()
        .zip(widths)
        .enumerate()
        .map(|(column, (cell, &width))| {
            if column == 0 {
                format!("{cell:<width$}")
            } else {
                format!("{cell:>width$}")
            }
        })
        .collect();
    format!("| {} |\n", padded.join(" | "))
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
pub fn json(sources: &[(String, Counts)], total: &Counts) -> serde_json::Result<String> {
    #[derive(Serialize)]
    struct Source<'a> {
        source: &'a str,
        #[serde(flatten)]
        counts: &'a Counts,
    }
    #[derive(Serialize)]
    struct Report<'a> {
        sources: Vec<Source<'a>>,
        total: &'a Counts,
    }
    let report = Report {
        sources: sources
            .iter()
            .map(|(name, counts)| Source {
                source: name,
                counts,
            })
            .collect(),
        total,
    };
    let mut out = serde_json::to_string_pretty(&report)?;
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(files: u64) -> Counts {
        Counts {
            files,
            files_bit_exact: files,
            lines: 12_345,
            fallback_lines: 1,
            dedup_saved_bytes: -7,
            ..Counts::default()
        }
    }

    #[test]
    fn table_has_a_row_per_source_and_the_total() {
        let sources = [("a|b\n".to_owned(), counts(1)), ("c".to_owned(), counts(2))];
        let table = table(&sources, &counts(3));
        let lines: Vec<&str> = table.lines().collect();
        assert_eq!(lines.len(), 5);
        assert!(lines[0].starts_with("| source    | files | bit-exact files |"));
        assert!(lines[1].starts_with("| :-------- | ----: | --------------: |"));
        assert!(lines[2].starts_with("| a\\|b\\n    |     1 |               1 | 12345 |"));
        assert!(lines[4].starts_with("| **total** |     3 |"));
        assert!(lines[4].ends_with("|                -7 |"));
        assert!(lines.iter().all(|line| line.len() == lines[0].len()));
    }

    #[test]
    fn json_names_every_number() {
        let json = json(&[("a".to_owned(), counts(1))], &counts(1)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["sources"][0]["source"], "a");
        assert_eq!(value["sources"][0]["fallback_lines"], 1);
        assert_eq!(value["total"]["files_bit_exact"], 1);
        assert_eq!(value["total"]["value_bytes"], 0);
        assert_eq!(value["total"]["dedup_saved_bytes"], -7);
        assert!(json.ends_with("}\n"));
    }
}
