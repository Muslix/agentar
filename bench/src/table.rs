//! Markdown tables as `bench` prints them: padded so they also read well in a terminal, the
//! first column aligned left, every other column (numbers) aligned right (ADR 0003); and the
//! numbers in their cells.

/// A Markdown table with `header` and one line per row. Every row has as many cells as the
/// header; a missing cell is printed empty, an extra one is dropped. A column is at least two
/// characters wide, so its alignment cell has a dash.
pub fn markdown(header: &[String], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = header
        .iter()
        .map(|cell| cell.chars().count().max(2))
        .collect();
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let dashes = |width: usize| "-".repeat(width.saturating_sub(1));
    let align: Vec<String> = widths
        .iter()
        .enumerate()
        .map(|(column, &width)| {
            if column == 0 {
                format!(":{}", dashes(width))
            } else {
                format!("{}:", dashes(width))
            }
        })
        .collect();
    let mut out = line(header, &widths);
    out.push_str(&line(&align, &widths));
    for row in rows {
        out.push_str(&line(row, &widths));
    }
    out
}

/// One table line: the first cell aligned left, the others aligned right.
fn line(cells: &[String], widths: &[usize]) -> String {
    let padded: Vec<String> = widths
        .iter()
        .enumerate()
        .map(|(column, &width)| {
            let cell = cells.get(column).map_or("", String::as_str);
            if column == 0 {
                format!("{cell:<width$}")
            } else {
                format!("{cell:>width$}")
            }
        })
        .collect();
    format!("| {} |\n", padded.join(" | "))
}

/// A name from the data (a source directory) as a table cell: `|` and control characters
/// escaped, so a name cannot break the table.
pub fn cell(name: &str) -> String {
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

/// Seconds with three decimals.
pub fn seconds(value: f64) -> String {
    format!("{value:.3}")
}

/// `value / unit` with one decimal, rounded half up; `-` for unit 0.
pub fn tenths(value: u64, unit: u64) -> String {
    fixed(u128::from(value), u128::from(unit), 10)
}

/// `value / unit` with two decimals, rounded half up; `-` for unit 0.
pub fn hundredths(value: u128, unit: u128) -> String {
    fixed(value, unit, 100)
}

/// `value / unit` with three decimals, rounded half up; `-` for unit 0.
pub fn thousandths(value: u128, unit: u128) -> String {
    fixed(value, unit, 1000)
}

/// `part` of `whole` in percent with one decimal, rounded half up; `-` when `whole` is 0.
pub fn percent(part: u64, whole: u64) -> String {
    let share = fixed(u128::from(part).saturating_mul(100), u128::from(whole), 10);
    if whole == 0 {
        share
    } else {
        format!("{share} %")
    }
}

/// `value / unit` with `scale` (10, 100 or 1000) steps per unit, rounded half up; `-` for
/// unit 0.
fn fixed(value: u128, unit: u128, scale: u128) -> String {
    let steps = value
        .saturating_mul(scale)
        .saturating_add(unit / 2)
        .checked_div(unit);
    let digits = match scale {
        1000 => 3,
        100 => 2,
        _ => 1,
    };
    steps.map_or_else(
        || "-".to_owned(),
        |steps| {
            let whole = steps.checked_div(scale).unwrap_or_default();
            let part = steps.checked_rem(scale).unwrap_or_default();
            format!("{whole}.{part:0digits$}")
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|&cell| cell.to_owned()).collect()
    }

    #[test]
    fn columns_are_padded_and_aligned() {
        let header = strings(&["name", "n"]);
        let rows = [strings(&["a", "1234"]), strings(&["äöü long", "5"])];
        let expected = "\
| name     |    n |
| :------- | ---: |
| a        | 1234 |
| äöü long |    5 |
";
        assert_eq!(markdown(&header, &rows), expected);
    }

    #[test]
    fn missing_cells_are_empty_and_extra_cells_dropped() {
        let header = strings(&["a", "b"]);
        let rows = [strings(&["x"]), strings(&["y", "1", "dropped"])];
        let expected = "\
| a  |  b |
| :- | -: |
| x  |    |
| y  |  1 |
";
        assert_eq!(markdown(&header, &rows), expected);
    }

    #[test]
    fn names_are_escaped() {
        assert_eq!(cell("a|b\n\tc"), "a\\|b\\n\\tc");
        assert_eq!(cell("plain"), "plain");
    }

    #[test]
    fn numbers_round_half_up() {
        assert_eq!(hundredths(1000, 3), "333.33");
        assert_eq!(hundredths(2, 3), "0.67");
        assert_eq!(hundredths(1, 0), "-");
        assert_eq!(thousandths(8, 3), "2.667");
        assert_eq!(thousandths(1, 2000), "0.001");
        assert_eq!(thousandths(1, 2001), "0.000");
        assert_eq!(thousandths(1, 0), "-");
        assert_eq!(tenths(1536, 1024), "1.5");
        assert_eq!(tenths(0, 1024), "0.0");
        assert_eq!(tenths(1, 0), "-");
        assert_eq!(seconds(1.25), "1.250");
    }

    #[test]
    fn percent_has_one_decimal_rounded_half_up() {
        assert_eq!(percent(0, 0), "-");
        assert_eq!(percent(0, 7), "0.0 %");
        assert_eq!(percent(7, 7), "100.0 %");
        assert_eq!(percent(1, 3), "33.3 %");
        assert_eq!(percent(2, 3), "66.7 %");
        assert_eq!(percent(1, 2000), "0.1 %");
        assert_eq!(percent(1, 2001), "0.0 %");
        assert_eq!(percent(u64::MAX, u64::MAX), "100.0 %");
    }
}
