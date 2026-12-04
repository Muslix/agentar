//! Output of `analyze --near-duplicates`: a Markdown table per source and one for all of them,
//! or JSON with the counts. Numbers and source names only.

use serde::Serialize;

use super::{Counts, Sizes, Tier};
use crate::table::{self, percent};

/// Name of the section that sums up all sources.
const TOTAL: &str = "total";

impl Tier {
    /// The row label in the table.
    fn label(self) -> &'static str {
        match self {
            Self::Exact => "exact duplicates",
            Self::Under10 => "difference under 10 %",
            Self::Under30 => "difference 10 to 30 %",
            Self::New => "new",
        }
    }
}

/// One section per source and one for the total: a heading with the name, the files, bytes and
/// the share of long strings in them, then a table with one row per tier and one for all long
/// strings. Shares of a tier are of the bytes of all long strings; saved is what the deltas save
/// of zstd alone. Exact duplicates have no zstd numbers; a share of nothing is `-`.
pub fn table(sources: &[(String, Counts)], total: &Counts) -> String {
    let sections: Vec<String> = sources
        .iter()
        .map(|(name, counts)| section(&table::cell(name), counts))
        .chain([section(TOTAL, total)])
        .collect();
    sections.join("\n")
}

fn section(name: &str, counts: &Counts) -> String {
    let all = counts.long_strings();
    let header = [
        "long strings",
        "strings",
        "bytes",
        "share",
        "zstd alone",
        "zstd with deltas",
        "saved",
    ]
    .map(str::to_owned);
    let mut rows: Vec<Vec<String>> = Tier::ALL
        .iter()
        .map(|&tier| {
            row(
                tier.label(),
                &counts.tier(tier),
                all.bytes,
                tier != Tier::Exact,
            )
        })
        .collect();
    rows.push(row("all", &all, all.bytes, true));
    format!(
        "## {name}\n\n{} files, {} bytes, long strings {} of them.\n\n{}",
        counts.files,
        counts.bytes,
        percent(all.bytes, counts.bytes),
        table::markdown(&header, &rows)
    )
}

/// One row: `label`, the strings and bytes, their share of `bytes`, and the zstd numbers if
/// `compressed`.
fn row(label: &str, sizes: &Sizes, bytes: u64, compressed: bool) -> Vec<String> {
    let zstd = if compressed {
        let saved = sizes.zstd_alone.saturating_sub(sizes.zstd_delta);
        [
            sizes.zstd_alone.to_string(),
            sizes.zstd_delta.to_string(),
            percent(saved, sizes.zstd_alone),
        ]
    } else {
        ["-", "-", "-"].map(str::to_owned)
    };
    [
        label.to_owned(),
        sizes.strings.to_string(),
        sizes.bytes.to_string(),
        percent(sizes.bytes, bytes),
    ]
    .into_iter()
    .chain(zstd)
    .collect()
}

/// The numbers of one source or of the total.
#[derive(Debug, Serialize)]
struct Summary {
    files: u64,
    bytes: u64,
    long_strings: Sizes,
    exact_duplicates: Sizes,
    difference_under_10: Sizes,
    difference_10_to_30: Sizes,
    new: Sizes,
}

impl From<&Counts> for Summary {
    fn from(counts: &Counts) -> Self {
        Self {
            files: counts.files,
            bytes: counts.bytes,
            long_strings: counts.long_strings(),
            exact_duplicates: counts.tier(Tier::Exact),
            difference_under_10: counts.tier(Tier::Under10),
            difference_10_to_30: counts.tier(Tier::Under30),
            new: counts.tier(Tier::New),
        }
    }
}

/// Pretty-printed JSON: `{"sources": [{"source": …, numbers…}, …], "total": {numbers…}}`.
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
    fn a_source_without_long_strings_has_no_shares() {
        let sources = [("a|b".to_owned(), Counts::default())];
        let table = table(&sources, &Counts::default());
        let expected = "\
## a\\|b

0 files, 0 bytes, long strings - of them.

| long strings          | strings | bytes | share | zstd alone | zstd with deltas | saved |
| :-------------------- | ------: | ----: | ----: | ---------: | ---------------: | ----: |
| exact duplicates      |       0 |     0 |     - |          - |                - |     - |
| difference under 10 % |       0 |     0 |     - |          0 |                0 |     - |
| difference 10 to 30 % |       0 |     0 |     - |          0 |                0 |     - |
| new                   |       0 |     0 |     - |          0 |                0 |     - |
| all                   |       0 |     0 |     - |          0 |                0 |     - |
";
        let (first, total) = table.split_once("\n## total\n").expect("two sections");
        assert_eq!(first, expected);
        assert_eq!(total, &expected["## a\\|b\n".len()..]);
    }
}
