//! Markdown tables as `bench` prints them: padded so they also read well in a terminal, the
//! first column aligned left, every other column (numbers) aligned right (ADR 0003).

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
}
