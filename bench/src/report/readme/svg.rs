//! A chart of horizontal bars as SVG, for a light or a dark page (ADR 0028): the title, which
//! way is better, a grid with labels below, lines across the bars with their label above, and
//! per bar its name with a note under it, the bar from zero and its value at the end. One bar
//! may be highlighted, the rest are gray. The caller gives every number and text; this module
//! only places them. Pure.

/// The fonts of every text.
const FONTS: &str = "system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif";

/// Pixels between the names and the zero line, between a bar and its value, and kept free at
/// the right edge.
const NAME_GAP: f64 = 12.0;
const VALUE_GAP: f64 = 6.0;
const EDGE: f64 = 8.0;

/// The least width for the bars; a chart with long names gets wider instead.
const LEAST_PLOT: f64 = 120.0;

/// Pixels kept free between the numbers of two neighbouring lines of the grid.
const TICK_GAP: f64 = 8.0;

/// The top of the grid with and without lines across it, whose labels need the room above.
const TOP: f64 = 66.0;
const TOP_WITH_LINES: f64 = 82.0;

/// The height of a bar, the distance from one bar to the next, and the radius of the rounded
/// end of a bar.
const BAR: f64 = 20.0;
const ROW: f64 = 32.0;
const RADIUS: f64 = 4.0;

/// The page a chart is drawn for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// Both, light first.
    pub fn both() -> [Self; 2] {
        [Self::Light, Self::Dark]
    }

    /// The name in a file name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn palette(self) -> &'static Palette {
        match self {
            Self::Light => &LIGHT,
            Self::Dark => &DARK,
        }
    }
}

/// The colours of one theme.
struct Palette {
    /// Title, names and values.
    text: &'static str,
    /// Subtitle, notes, labels of the grid and of the lines.
    muted: &'static str,
    /// The zero line and the other lines of the grid.
    zero: &'static str,
    grid: &'static str,
    /// The lines across the bars.
    line: &'static str,
    /// The highlighted bar and the others.
    highlight: &'static str,
    bar: &'static str,
    /// Around the value at the end of a bar, the colour of the page, so that a line behind it
    /// does not cross it.
    halo: &'static str,
}

const LIGHT: Palette = Palette {
    text: "#191919",
    muted: "#666666",
    zero: "#c2c2c2",
    grid: "#e7e7e7",
    line: "#8a8a8a",
    highlight: "#257de0",
    bar: "#8a8a8a",
    halo: "#ffffff",
};

const DARK: Palette = Palette {
    text: "#efefef",
    muted: "#9c9c9c",
    zero: "#474747",
    grid: "#303030",
    line: "#9c9c9c",
    highlight: "#338ced",
    bar: "#6e7681",
    halo: "#0d1117",
};

/// Whether a longer bar is better.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Better {
    Higher,
    Lower,
}

impl Better {
    /// The arrow and the words under the title.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Higher => ("↑", "Higher"),
            Self::Lower => ("↓", "Lower"),
        }
    }
}

/// One bar.
pub struct Bar {
    pub name: String,
    /// Where the bar ends, in the unit of the grid.
    pub value: f64,
    /// The value as written at the end of the bar.
    pub label: String,
    /// A short line under the name; empty for none.
    pub note: String,
    /// Drawn in colour, name and value in bold.
    pub highlight: bool,
}

/// A line across the bars at a value, with its label above.
pub struct Line {
    pub at: f64,
    pub label: String,
}

/// A chart: its texts, its bars in the order drawn, top first, and its lines.
pub struct Chart {
    pub title: String,
    pub better: Better,
    /// What the values are, after which way is better.
    pub unit: String,
    /// The width the chart is drawn for; it gets wider when the names need it.
    pub width: f64,
    pub bars: Vec<Bar>,
    pub lines: Vec<Line>,
    /// After each number of the grid: `×`, ` s`.
    pub suffix: &'static str,
}

/// Where everything goes, the same in both themes.
struct Layout {
    width: f64,
    /// The zero line; the names end [`NAME_GAP`] before it.
    left: f64,
    /// Pixels per unit of the grid.
    scale: f64,
    top: f64,
    bottom: f64,
    /// The numbers of the grid, a line at none of them.
    ticks: Vec<f64>,
}

impl Layout {
    fn of(chart: &Chart) -> Self {
        let names = widest(chart.bars.iter().map(|bar| {
            text_width(&bar.name, 13.0, bar.highlight).max(text_width(&bar.note, 11.0, false))
        }));
        let left = (names + NAME_GAP).ceil();
        let values = widest(
            chart
                .bars
                .iter()
                .map(|bar| text_width(&bar.label, 13.0, bar.highlight)),
        );
        let lines = widest(
            chart
                .lines
                .iter()
                .map(|line| text_width(&line.label, 12.0, false) / 2.0),
        );
        let reserve = (values + VALUE_GAP).max(lines) + EDGE;
        let width = chart.width.max((left + LEAST_PLOT + reserve).ceil());
        let end = widest(
            chart
                .bars
                .iter()
                .map(|bar| bar.value)
                .chain(chart.lines.iter().map(|line| line.at)),
        );
        let end = if end > 0.0 { end } else { 1.0 };
        let top = if chart.lines.is_empty() {
            TOP
        } else {
            TOP_WITH_LINES
        };
        let bottom = chart.bars.iter().fold(top + 4.0, |bottom, _| bottom + ROW);
        let scale = (width - reserve - left) / end;
        Self {
            width,
            left,
            scale,
            top,
            bottom,
            ticks: ticks(chart, end, scale),
        }
    }

    /// Where `value` is.
    fn x(&self, value: f64) -> f64 {
        self.left + value * self.scale
    }
}

/// The numbers of the grid up to `end`, about four steps apart, without those where a line of
/// the chart is. Where the numbers would not fit at `scale` pixels per unit, with [`TICK_GAP`]
/// between neighbours, the step grows until they do: a narrow chart gets fewer lines.
fn ticks(chart: &Chart, end: f64, scale: f64) -> Vec<f64> {
    let mut spacing = step(end / 4.0);
    loop {
        let ticks = ticks_apart(chart, end, spacing);
        if numbers_fit(chart, &ticks, scale) {
            return ticks;
        }
        // The next larger step; any factor below 1.25 skips none of them.
        spacing = step(spacing * 1.1);
    }
}

/// The numbers of the grid up to `end`, `spacing` apart, without those where a line of the
/// chart is.
fn ticks_apart(chart: &Chart, end: f64, spacing: f64) -> Vec<f64> {
    (0..=4)
        .map(|count| f64::from(count) * spacing)
        .filter(|&tick| tick <= end * (1.0 + 1e-9))
        .filter(|&tick| {
            !chart
                .lines
                .iter()
                .any(|line| (line.at - tick).abs() < spacing / 1000.0)
        })
        .collect()
}

/// Whether the numbers of `ticks`, each centred under its line at `scale` pixels per unit,
/// leave at least [`TICK_GAP`] between neighbours, by their estimated widths.
fn numbers_fit(chart: &Chart, ticks: &[f64], scale: f64) -> bool {
    let half = |tick: f64| text_width(&tick_label(chart, tick), 12.0, false) / 2.0;
    ticks
        .iter()
        .zip(ticks.iter().skip(1))
        .all(|(&a, &b)| (b - a) * scale >= half(a) + TICK_GAP + half(b))
}

/// The number of a line of the grid as written below it: `0.5×`, `1000 s`.
fn tick_label(chart: &Chart, tick: f64) -> String {
    format!("{}{}", number(tick), chart.suffix)
}

/// The chart as an SVG file for `theme`, with a final newline.
pub fn svg(chart: &Chart, theme: Theme) -> String {
    let colour = theme.palette();
    let layout = Layout::of(chart);
    let height = layout.bottom + 50.0;
    let (arrow, better) = chart.better.words();
    let mut out = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
             viewBox=\"0 0 {width} {height}\" font-family=\"{FONTS}\" role=\"img\" \
             aria-labelledby=\"t d\">",
            width = layout.width
        ),
        format!(
            "  <title id=\"t\">{} ({} is better)</title>",
            escape(&chart.title),
            better.to_lowercase()
        ),
        format!("  <desc id=\"d\">{}</desc>", escape(&summary(chart))),
        format!(
            "  <text x=\"0\" y=\"22\" font-size=\"16\" font-weight=\"600\" fill=\"{}\">{}</text>",
            colour.text,
            escape(&chart.title)
        ),
        format!(
            "  <text x=\"0\" y=\"44\" font-size=\"13\" fill=\"{}\"><tspan font-weight=\"600\" \
             fill=\"{}\">{arrow} {better} is better</tspan>  ·  {}</text>",
            colour.muted,
            colour.text,
            escape(&chart.unit)
        ),
    ];
    out.extend(grid(chart, &layout, colour));
    out.extend(lines(chart, &layout, colour));
    let mut y = layout.top + 8.0;
    for bar in &chart.bars {
        out.extend(bar_lines(bar, y, &layout, colour));
        y += ROW;
    }
    out.push("</svg>\n".to_owned());
    out.join("\n")
}

/// The alternative text of the chart: title, which way is better, every bar and every line.
pub fn alt(chart: &Chart) -> String {
    let (_, better) = chart.better.words();
    format!(
        "{}, {} is better: {}",
        chart.title,
        better.to_lowercase(),
        summary(chart)
    )
}

/// Every bar with its value and note, then the labels of the lines.
fn summary(chart: &Chart) -> String {
    let bars: Vec<String> = chart
        .bars
        .iter()
        .map(|bar| {
            if bar.note.is_empty() {
                format!("{} {}", bar.name, bar.label)
            } else {
                format!("{} {} ({})", bar.name, bar.label, bar.note)
            }
        })
        .collect();
    let lines: Vec<&str> = chart.lines.iter().map(|line| line.label.as_str()).collect();
    if lines.is_empty() {
        bars.join("; ")
    } else {
        format!("{}; {}", bars.join("; "), lines.join(", "))
    }
}

/// The lines of the grid and their numbers below.
fn grid(chart: &Chart, layout: &Layout, colour: &Palette) -> Vec<String> {
    layout
        .ticks
        .iter()
        .flat_map(|&tick| {
            let x = layout.x(tick);
            let stroke = if tick > 0.0 { colour.grid } else { colour.zero };
            [
                format!(
                    "  <line x1=\"{x:.1}\" y1=\"{}\" x2=\"{x:.1}\" y2=\"{}\" stroke=\"{stroke}\" \
                     stroke-width=\"1\"/>",
                    layout.top, layout.bottom
                ),
                format!(
                    "  <text x=\"{x:.1}\" y=\"{}\" font-size=\"12\" fill=\"{}\" \
                     text-anchor=\"middle\">{}</text>",
                    layout.bottom + 18.0,
                    colour.muted,
                    escape(&tick_label(chart, tick))
                ),
            ]
        })
        .collect()
}

/// The lines across the bars and their labels above.
fn lines(chart: &Chart, layout: &Layout, colour: &Palette) -> Vec<String> {
    chart
        .lines
        .iter()
        .flat_map(|line| {
            let x = layout.x(line.at);
            [
                format!(
                    "  <line x1=\"{x:.1}\" y1=\"{}\" x2=\"{x:.1}\" y2=\"{}\" stroke=\"{}\" \
                     stroke-width=\"1\"/>",
                    layout.top - 12.0,
                    layout.bottom,
                    colour.line
                ),
                format!(
                    "  <text x=\"{x:.1}\" y=\"{}\" font-size=\"12\" fill=\"{}\" \
                     text-anchor=\"middle\">{}</text>",
                    layout.top - 17.0,
                    colour.muted,
                    escape(&line.label)
                ),
            ]
        })
        .collect()
}

/// One bar whose top is at `y`: its name and note, the bar, and its value.
fn bar_lines(bar: &Bar, y: f64, layout: &Layout, colour: &Palette) -> Vec<String> {
    let weight = if bar.highlight {
        " font-weight=\"600\""
    } else {
        ""
    };
    let name_x = layout.left - NAME_GAP;
    let mut out = vec![format!(
        "  <text x=\"{name_x}\" y=\"{}\" font-size=\"13\"{weight} fill=\"{}\" \
         text-anchor=\"end\">{}</text>",
        y + 14.0,
        colour.text,
        escape(&bar.name)
    )];
    if !bar.note.is_empty() {
        out.push(format!(
            "  <text x=\"{name_x}\" y=\"{}\" font-size=\"11\" fill=\"{}\" \
             text-anchor=\"end\">{}</text>",
            y + 27.0,
            colour.muted,
            escape(&bar.note)
        ));
    }
    let end = layout.x(bar.value.max(0.0));
    let fill = if bar.highlight {
        colour.highlight
    } else {
        colour.bar
    };
    out.push(format!(
        "  <path d=\"{}\" fill=\"{fill}\"/>",
        path(layout.left, end, y)
    ));
    out.push(format!(
        "  <text x=\"{:.1}\" y=\"{}\" font-size=\"13\"{weight} fill=\"{}\" stroke=\"{}\" \
         stroke-width=\"4\" stroke-linejoin=\"round\" paint-order=\"stroke\">{}</text>",
        end + VALUE_GAP,
        y + 14.0,
        colour.text,
        colour.halo,
        escape(&bar.label)
    ));
    out
}

/// A bar from `left` to `end` with its top at `y`, the corners at the end rounded.
fn path(left: f64, end: f64, y: f64) -> String {
    let radius = RADIUS.min((end - left) / 2.0);
    let corner = end - radius;
    format!(
        "M{left:.1},{y:.1}H{corner:.1}A{radius:.1},{radius:.1} 0 0 1 {end:.1},{:.1}\
         V{:.1}A{radius:.1},{radius:.1} 0 0 1 {corner:.1},{:.1}H{left:.1}Z",
        y + radius,
        y + BAR - radius,
        y + BAR
    )
}

/// The largest of `values`, 0 for none.
fn widest(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(0.0, f64::max)
}

/// The distance between the lines of the grid for about four of them up to `4 * raw`: the
/// smallest of 1, 2, 2.5, 5 and 10 times a power of ten that is at least `raw`.
fn step(raw: f64) -> f64 {
    let mut unit = 1.0;
    while unit * 10.0 <= raw {
        unit *= 10.0;
    }
    while unit > raw {
        unit /= 10.0;
    }
    [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|times| times * unit)
        .find(|&step| step >= raw)
        .unwrap_or(raw)
}

/// A number of the grid with up to three decimals and no trailing zeros: `0`, `0.5`, `20`.
fn number(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// About how wide `text` is in pixels at `size`: a little wider than in the common sans-serif
/// fonts, so that a name is not cut off at the left edge.
fn text_width(text: &str, size: f64, bold: bool) -> f64 {
    let ems: f64 = text.chars().map(em).sum();
    ems * size * if bold { 1.07 } else { 1.0 }
}

/// About how wide a character is, in units of the font size.
fn em(c: char) -> f64 {
    match c {
        'i' | 'j' | 'l' | '.' | ',' | ';' | ':' | '\'' | '!' | '|' => 0.25,
        ' ' | 'f' | 't' | 'r' | 'I' | '(' | ')' | '[' | ']' | '-' => 0.34,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.86,
        'A'..='Z' => 0.68,
        _ => 0.58,
    }
}

/// `text` as XML character data or attribute value: `&`, `<`, `>` and `"` as entities, control
/// characters written out, which XML does not allow.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if c.is_control() => out.extend(c.escape_default()),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn bar(name: &str, value: f64) -> Bar {
        Bar {
            name: name.to_owned(),
            value,
            label: format!("{value}"),
            note: String::new(),
            highlight: false,
        }
    }

    fn close(found: f64, expected: f64) -> bool {
        (found - expected).abs() < 1e-9
    }

    fn chart(bars: Vec<Bar>) -> Chart {
        Chart {
            title: "Title".to_owned(),
            better: Better::Lower,
            unit: "unit".to_owned(),
            width: 430.0,
            bars,
            lines: Vec::new(),
            suffix: " s",
        }
    }

    #[test]
    fn the_grid_has_about_four_steps() {
        let cases = [
            (0.5, 0.5),
            (0.3, 0.5),
            (0.22, 0.25),
            (0.15, 0.2),
            (1.0, 1.0),
            (7.5, 10.0),
            (15.2, 20.0),
            (168.5, 200.0),
            (2600.0, 5000.0),
        ];
        for (raw, expected) in cases {
            assert!(close(step(raw), expected), "{raw}: {}", step(raw));
        }
        assert_eq!(number(0.0), "0");
        assert_eq!(number(3.0 * step(0.15)), "0.6");
        assert_eq!(number(1.5), "1.5");
        assert_eq!(number(200.0), "200");
    }

    #[test]
    fn a_line_takes_the_place_of_its_number_of_the_grid() {
        let mut found = chart(vec![bar("a", 1.09)]);
        found.lines = vec![Line {
            at: 2.0,
            label: "goal 2×".to_owned(),
        }];
        assert_eq!(Layout::of(&found).ticks, [0.0, 0.5, 1.0, 1.5]);
        assert!(close(Layout::of(&found).top, TOP_WITH_LINES));
        found.lines.clear();
        assert_eq!(Layout::of(&found).ticks, [0.0, 0.5, 1.0]);
        assert!(close(Layout::of(&found).top, TOP));
    }

    #[test]
    fn long_names_widen_the_chart_and_short_ones_do_not() {
        let short = Layout::of(&chart(vec![bar("xz", 1.0)]));
        assert!(close(short.width, 430.0), "{}", short.width);
        let long = Layout::of(&chart(vec![bar(&"m".repeat(40), 1.0)]));
        assert!(long.width > 430.0, "{}", long.width);
        assert!(long.width - long.left >= LEAST_PLOT, "{}", long.left);
        // The longest name ends at the gap before the zero line and starts inside the chart.
        assert!(long.left - NAME_GAP >= text_width(&"m".repeat(40), 13.0, false));
    }

    /// Whether no two numbers of the grid of `chart` overlap, nor come closer than
    /// [`TICK_GAP`], by their estimated widths at the places where they are drawn.
    fn numbers_apart(chart: &Chart) -> bool {
        let layout = Layout::of(chart);
        let spans: Vec<(f64, f64)> = layout
            .ticks
            .iter()
            .map(|&tick| {
                let half = text_width(&tick_label(chart, tick), 12.0, false) / 2.0;
                (layout.x(tick) - half, layout.x(tick) + half)
            })
            .collect();
        spans
            .windows(2)
            .all(|pair| pair[0].1 + TICK_GAP <= pair[1].0 + 1e-9)
    }

    #[test]
    fn long_names_and_long_times_thin_out_the_grid() {
        // As the time chart of a slow test set: names that leave the least width for the bars,
        // and times up to half an hour. About four steps would be 0 s, 500 s, 1000 s and
        // 1500 s, 34 pixels apart, too close for their numbers.
        let name = "bench proto deltas, zstd -19 per stream";
        let bars = [2.3, 19.0, 183.7, 1776.4]
            .into_iter()
            .map(|value| Bar {
                label: format!("{value} s"),
                note: "invented prototype".to_owned(),
                highlight: true,
                ..bar(name, value)
            })
            .collect();
        let found = chart(bars);
        let layout = Layout::of(&found);
        let plot = layout.scale * 1776.4;
        assert!((LEAST_PLOT..LEAST_PLOT + 1.0).contains(&plot), "{plot}");
        assert_eq!(layout.ticks, [0.0, 1000.0]);
        assert!(numbers_apart(&found));
        assert!(!numbers_fit(
            &found,
            &[0.0, 500.0, 1000.0, 1500.0],
            layout.scale
        ));
        // Without the long names the same times keep about four steps.
        let short = chart(vec![bar("xz", 1776.4)]);
        assert_eq!(Layout::of(&short).ticks, [0.0, 500.0, 1000.0, 1500.0]);
        assert!(numbers_apart(&short));
    }

    proptest! {
        #[test]
        fn numbers_of_the_grid_never_overlap(
            names in proptest::collection::vec("[a-zA-Z0-9 ,.()-]{0,60}", 1..8),
            values in proptest::collection::vec(0.0_f64..1e7, 1..8),
            wide in any::<bool>(),
            suffix in prop::sample::select(vec!["", " s", "×"]),
            lines in any::<bool>(),
        ) {
            let bars = names
                .iter()
                .zip(values.iter().cycle())
                .map(|(name, &value)| bar(name, value))
                .collect();
            let mut found = chart(bars);
            found.width = if wide { 720.0 } else { 430.0 };
            found.suffix = suffix;
            if lines {
                found.lines = vec![
                    Line { at: 1.3, label: "minimum 1.3×".to_owned() },
                    Line { at: 2.0, label: "goal 2×".to_owned() },
                ];
            }
            let layout = Layout::of(&found);
            prop_assert!(numbers_apart(&found), "{:?}", layout.ticks);
            // A line takes the place of the number it is on, and next to large values the
            // lines at 1.3 and 2 count as on 0.
            if !lines {
                prop_assert_eq!(layout.ticks.first().copied(), Some(0.0));
            }
            prop_assert!(layout.ticks.windows(2).all(|pair| pair[0] < pair[1]));
        }
    }

    #[test]
    fn bars_of_zero_still_draw_a_grid() {
        let layout = Layout::of(&chart(vec![bar("a", 0.0), bar("b", 0.0)]));
        assert_eq!(layout.ticks, [0.0, 0.25, 0.5, 0.75, 1.0]);
        assert!(
            close(layout.bottom, TOP + 4.0 + 2.0 * ROW),
            "{}",
            layout.bottom
        );
        assert_eq!(
            path(10.0, 10.0, 0.0),
            "M10.0,0.0H10.0A0.0,0.0 0 0 1 10.0,0.0V20.0A0.0,0.0 0 0 1 10.0,20.0H10.0Z"
        );
        assert_eq!(
            path(10.0, 13.0, 0.0),
            "M10.0,0.0H11.5A1.5,1.5 0 0 1 13.0,1.5V18.5A1.5,1.5 0 0 1 11.5,20.0H10.0Z"
        );
    }

    #[test]
    fn text_from_the_data_is_escaped() {
        assert_eq!(
            escape("a & <b> \"c\"\u{7}"),
            "a &amp; &lt;b&gt; &quot;c&quot;\\u{7}"
        );
        let svg = svg(&chart(vec![bar("<x>", 1.0)]), Theme::Dark);
        assert!(svg.contains(">&lt;x&gt;</text>"), "{svg}");
        assert!(!svg.contains("<x>"), "{svg}");
    }

    #[test]
    fn wider_characters_count_more() {
        assert!(text_width("mm", 10.0, false) > text_width("nn", 10.0, false));
        assert!(text_width("nn", 10.0, false) > text_width("ii", 10.0, false));
        assert!(text_width("n", 10.0, true) > text_width("n", 10.0, false));
        assert!(text_width("AB", 10.0, false) > text_width("ab", 10.0, false));
        assert!(text_width("ab", 10.0, false) > text_width("tr", 10.0, false));
    }
}
