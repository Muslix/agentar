//! `check-links`: relative links in the Markdown files that git tracks lead to existing paths.
//!
//! Read are inline links and images (`[text](target)`, `![alt](target)`, the target also in
//! angle brackets) and link reference definitions (`[label]: target`) at the start of a
//! paragraph, outside fenced code blocks and code spans. Not checked, and never fetched: a
//! target with a scheme (`https:`, `mailto:` …), one starting with `//`, and one that is only
//! an anchor (`#…`). Of the others, the anchor and the query are dropped and percent escapes
//! decoded; a path starting with `/` is resolved against the root, any other against the
//! directory of the file. It must stay inside the repository and exist in the file system, as
//! a file or a directory. Indented code blocks, HTML tags, and definitions in block quotes or
//! after other text are not read.

use std::path::Path;
use std::str::Chars;

use crate::repo;

/// The repository root, as `scripts/ci.sh` runs from there.
pub const DEFAULT_DIR: &str = ".";

/// The Markdown files to check, as a git pathspec.
const MARKDOWN: &str = "*.md";

/// A link in a Markdown text.
#[derive(Debug, PartialEq, Eq)]
pub struct Link {
    /// The line it is on, from 1.
    pub line: usize,
    /// The target as written, backslash escapes resolved.
    pub target: String,
}

/// Where the target of a link leads.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// Not checked: a URL with a scheme or `//`, an anchor in the same file, or nothing.
    Skipped,
    /// A path relative to the root, its parts joined with `/`, empty for the root itself.
    Path(String),
    /// Out of the repository, through `..`.
    Outside,
}

/// The links in the Markdown text `text`, by line, see the module documentation.
pub fn links(text: &str) -> Vec<Link> {
    let mut found = Vec::new();
    for block in blocks(text) {
        found.extend(definitions(&block));
        found.extend(inline_links(&block));
    }
    found.sort_by_key(|link| link.line);
    found
}

/// Where `target`, a link in the Markdown file `file` (relative to the root), leads.
pub fn resolve(file: &str, target: &str) -> Target {
    if target.is_empty() || target.starts_with('#') || target.starts_with("//") {
        return Target::Skipped;
    }
    if has_scheme(target) {
        return Target::Skipped;
    }
    let path = decode(target.split(['?', '#']).next().unwrap_or_default());
    let (base, path) = match path.strip_prefix('/') {
        Some(from_root) => ("", from_root),
        None => (directory(file), path.as_str()),
    };
    normalise(base, path).map_or(Target::Outside, Target::Path)
}

/// Checks the links in `text`, the content of the Markdown file `file`; `exists` tells whether
/// a path relative to the root exists. Gives the number of links checked, and one line for each
/// broken one.
pub fn check(file: &str, text: &str, exists: impl Fn(&str) -> bool) -> (usize, Vec<String>) {
    let mut checked = 0_usize;
    let mut report = Vec::new();
    for Link { line, target } in links(text) {
        let problem = match resolve(file, &target) {
            Target::Skipped => continue,
            Target::Path(path) if exists(&path) => None,
            Target::Path(path) => Some(format!("{path} does not exist")),
            Target::Outside => Some("it leads out of the repository".to_owned()),
        };
        checked = checked.saturating_add(1);
        report.extend(
            problem.map(|problem| format!("{file}:{line}: broken link {target}: {problem}")),
        );
    }
    (checked, report)
}

/// Checks the Markdown files git tracks below `root`, see [`check`]. Gives a summary, or one line
/// for each broken link.
pub fn run(root: &Path) -> Result<String, String> {
    let files = repo::tracked_files(root, &[MARKDOWN])?;
    let exists = |path: &str| root.join(path).exists();
    let mut links = 0_usize;
    let mut report = Vec::new();
    for file in &files {
        let data = repo::read(root, file)?;
        // Bytes that are not UTF-8 become replacement characters; check-editorconfig reports
        // them.
        let (checked, broken) = check(file, &String::from_utf8_lossy(&data), exists);
        links = links.saturating_add(checked);
        report.extend(broken);
    }
    if !report.is_empty() {
        return Err(report.join("\n"));
    }
    Ok(format!(
        "{links} relative links in {} Markdown files, none broken",
        files.len()
    ))
}

/// Lines of a Markdown text without a blank line between them, outside fenced code blocks.
struct Block<'a> {
    /// The number of its first line, from 1.
    first: usize,
    lines: Vec<&'a str>,
}

/// The blocks of `text`.
fn blocks(text: &str) -> Vec<Block<'_>> {
    let mut blocks = Vec::new();
    let mut current: Option<Block<'_>> = None;
    let mut fence: Option<Fence> = None;
    for (number, line) in (1_usize..).zip(text.lines()) {
        if let Some(open) = fence {
            if open.closed_by(line) {
                fence = None;
            }
            continue;
        }
        fence = Fence::opened_by(line);
        if fence.is_some() || line.trim().is_empty() {
            blocks.extend(current.take());
            continue;
        }
        current
            .get_or_insert_with(|| Block {
                first: number,
                lines: Vec::new(),
            })
            .lines
            .push(line);
    }
    blocks.extend(current);
    blocks
}

/// A code fence: three or more backticks or tildes at the start of a line, after any
/// indentation (code blocks in list items are indented).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fence {
    mark: char,
    len: usize,
}

impl Fence {
    /// The fence `line` opens, if any. No backtick may follow a fence of backticks.
    fn opened_by(line: &str) -> Option<Self> {
        let (fence, info) = Self::parse(line)?;
        (fence.mark == '~' || !info.contains('`')).then_some(fence)
    }

    /// Whether `line` closes this fence: the same mark, at least as often, nothing after it.
    fn closed_by(self, line: &str) -> bool {
        Self::parse(line).is_some_and(|(fence, info)| {
            fence.mark == self.mark && fence.len >= self.len && info.trim().is_empty()
        })
    }

    /// The fence at the start of `line`, and the text after it.
    fn parse(line: &str) -> Option<(Self, &str)> {
        let rest = line.trim_start();
        let mark = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
        let info = rest.trim_start_matches(mark);
        let len = rest.len().saturating_sub(info.len());
        (len >= 3).then_some((Self { mark, len }, info))
    }
}

/// The link reference definitions that start `block`, one per line.
fn definitions(block: &Block<'_>) -> Vec<Link> {
    (block.first..)
        .zip(&block.lines)
        .map_while(|(line, text)| definition(text).map(|target| Link { line, target }))
        .collect()
}

/// The target of the link reference definition `line`: `[label]: target`, with at most three
/// spaces before it. A footnote (`[^label]: text`) is not one.
fn definition(line: &str) -> Option<String> {
    let rest = line.trim_start_matches(' ');
    let indent = line.len().saturating_sub(rest.len());
    let label = rest.strip_prefix('[').filter(|_| indent <= 3)?;
    let (label, after) = label.split_at_checked(label_end(label)?)?;
    let after = after.strip_prefix("]:")?;
    if label.trim().is_empty() || label.starts_with('^') {
        return None;
    }
    destination(after).filter(|target| !target.is_empty())
}

/// Where the label at the start of `text` ends: the first `]` that is not escaped. `None`
/// when a `[` comes first or there is no `]`.
fn label_end(text: &str) -> Option<usize> {
    let mut escaped = false;
    for (pos, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '[' => return None,
            ']' => return Some(pos),
            _ => {}
        }
    }
    None
}

/// The inline links and images in `block`: each `](` outside code spans and not escaped,
/// followed by a destination.
fn inline_links(block: &Block<'_>) -> Vec<Link> {
    let text = block.lines.join("\n");
    let mut found = Vec::new();
    let mut pos = 0_usize;
    while let Some(rest) = text.get(pos..).filter(|rest| !rest.is_empty()) {
        let step = if rest.starts_with('\\') {
            escape_len(rest)
        } else if rest.starts_with('`') {
            code_span_len(rest)
        } else {
            if let Some(target) = rest.strip_prefix("](").and_then(destination) {
                let breaks = text.get(..pos).unwrap_or_default().matches('\n').count();
                let line = block.first.saturating_add(breaks);
                found.push(Link { line, target });
            }
            rest.chars().next().map_or(1, char::len_utf8)
        };
        pos = pos.saturating_add(step);
    }
    found
}

/// The length of the escape at the start of `rest`, which starts with a backslash: with the
/// ASCII punctuation character after it, or the backslash alone.
fn escape_len(rest: &str) -> usize {
    match rest.chars().nth(1) {
        Some(c) if c.is_ascii_punctuation() => 2,
        _ => 1,
    }
}

/// The length of the code span at the start of `rest`, which starts with a backtick: up to the
/// next run of as many backticks. Without one, the run alone, which is then literal text.
fn code_span_len(rest: &str) -> usize {
    let open = backticks(rest);
    let mut pos = open;
    while let Some(found) = rest.get(pos..).and_then(|tail| tail.find('`')) {
        let start = pos.saturating_add(found);
        let run = rest.get(start..).map_or(0, backticks);
        pos = start.saturating_add(run);
        if run == open {
            return pos;
        }
    }
    open
}

/// The number of backticks at the start of `text`.
fn backticks(text: &str) -> usize {
    text.len()
        .saturating_sub(text.trim_start_matches('`').len())
}

/// The destination at the start of `text`, after spaces, tabs and a line break: in angle
/// brackets up to `>`, else up to a space, a control character or a `)` without its `(`.
/// Backslash escapes are resolved. `None` when the angle brackets are not closed on the line.
fn destination(text: &str) -> Option<String> {
    let text = text.trim_start_matches([' ', '\t', '\n']);
    match text.strip_prefix('<') {
        Some(inner) => in_angle_brackets(inner),
        None => Some(bare(text)),
    }
}

/// The destination `text` starts with, up to the closing `>`.
fn in_angle_brackets(text: &str) -> Option<String> {
    let mut target = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '>' => return Some(target),
            '<' | '\n' => return None,
            '\\' => push_escaped(&mut target, &mut chars),
            _ => target.push(c),
        }
    }
    None
}

/// The destination `text` starts with, without angle brackets.
fn bare(text: &str) -> String {
    let mut target = String::new();
    let mut depth = 0_usize;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => push_escaped(&mut target, &mut chars),
            ')' if depth == 0 => break,
            _ if c.is_ascii_whitespace() || c.is_ascii_control() => break,
            _ => {
                depth = match c {
                    '(' => depth.saturating_add(1),
                    ')' => depth.saturating_sub(1),
                    _ => depth,
                };
                target.push(c);
            }
        }
    }
    target
}

/// Appends what a backslash stands for: an ASCII punctuation character after it stands for
/// itself, before anything else the backslash is literal.
fn push_escaped(target: &mut String, chars: &mut Chars<'_>) {
    match chars.clone().next() {
        Some(c) if c.is_ascii_punctuation() => {
            target.push(c);
            chars.next();
        }
        _ => target.push('\\'),
    }
}

/// Whether `target` starts with a URI scheme, such as `https:` or `mailto:`.
fn has_scheme(target: &str) -> bool {
    target.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

/// `path` with its percent escapes (`%20`) decoded. A `%` without two hex digits stays, and
/// bytes that are not UTF-8 become replacement characters.
fn decode(path: &str) -> String {
    let mut bytes = Vec::with_capacity(path.len());
    let mut rest = path.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let escaped = tail
            .get(..2)
            .filter(|hex| byte == b'%' && hex.iter().all(u8::is_ascii_hexdigit))
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        if let Some(decoded) = escaped {
            bytes.push(decoded);
            rest = tail.get(2..).unwrap_or_default();
        } else {
            bytes.push(byte);
            rest = tail;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The directory of `file`, relative to the root; empty for the root.
fn directory(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// `path` resolved from the directory `base`, both relative to the root: empty parts and `.`
/// dropped, `..` going up. `None` when it goes up past the root.
fn normalise(base: &str, path: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in base.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The links of `text` as `(line, target)`.
    fn found(text: &str) -> Vec<(usize, String)> {
        links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect()
    }

    fn pairs(pairs: &[(usize, &str)]) -> Vec<(usize, String)> {
        pairs
            .iter()
            .map(|(line, target)| (*line, (*target).to_owned()))
            .collect()
    }

    #[test]
    fn inline_links_and_images_are_found() {
        let text = "# Title\n\
            \n\
            See [the ADR](docs/adr/0001-a.md) and ![a logo](img/logo.png \"Logo\").\n\
            A [link with a title](a.md 'title') and [angle brackets](<my file.md>).\n\
            [![badge](badge.svg)](https://example.com) [parens](a_(b).md)\n\
            [split\n\
            text](split.md) [over a line](\n\
            next-line.md)\n";
        assert_eq!(
            found(text),
            pairs(&[
                (3, "docs/adr/0001-a.md"),
                (3, "img/logo.png"),
                (4, "a.md"),
                (4, "my file.md"),
                (5, "badge.svg"),
                (5, "https://example.com"),
                (5, "a_(b).md"),
                (7, "split.md"),
                (7, "next-line.md"),
            ])
        );
    }

    #[test]
    fn empty_and_unclosed_destinations() {
        assert_eq!(
            found("[a]() [b](<>) [c](<open.md\nnext.md>) [d](e.md\n"),
            pairs(&[(1, ""), (1, ""), (2, "e.md")])
        );
        assert_eq!(found("[a](<x<y.md>) [b](<end"), pairs(&[]));
    }

    #[test]
    fn backslash_escapes() {
        let text = "\\[not\\](a.md) [a](b\\)c.md) [d](<e\\>f.md>) [g](h\\i.md) [j](k\\ l.md)\n\
                    [m](n.md\\";
        assert_eq!(
            found(text),
            pairs(&[
                (1, "b)c.md"),
                (1, "e>f.md"),
                (1, "h\\i.md"),
                (1, "k\\"),
                (2, "n.md\\"),
            ])
        );
    }

    #[test]
    fn reference_definitions_start_a_paragraph() {
        let text = "[a]: a.md\n\
            \x20  [b]:   <b c.md> \"title\"\n\
            [c\\]d]: c.md\n\
            text\n\
            [e]: not-a-definition.md\n\
            \n\
            \x20   [f]: indented-four.md\n\
            \n\
            [^1]: A footnote, not a link.\n\
            \n\
            [ ]: empty-label.md\n\
            \n\
            [g]:\n\
            \n\
            [h[i]: nested.md\n\
            \n\
            [j] k\n\
            \n\
            [l\n";
        assert_eq!(
            found(text),
            pairs(&[(1, "a.md"), (2, "b c.md"), (3, "c.md")])
        );
    }

    #[test]
    fn code_is_not_read() {
        let text = "```\n[a](fenced.md)\n```\n\
            ~~~~ rust\n[b](tilde.md)\n~~~\nstill [c](inside.md)\n~~~~\n\
            \x20 ```text\n  [d](indented.md)\n  ```\n\
            `[e](span.md)` and ``[f](`double`.md)`` but [g](after.md)\n\
            \n\
            `` unclosed [h](unclosed.md) `\n\
            \n\
            ``` not a fence ` [i](info.md)\n\
            \n\
            [j](``.md)\n\
            \n\
            ``a span [k](spans.md)\nover two lines``\n\
            \n\
            ```\n[l](open.md)\n";
        assert_eq!(
            found(text),
            pairs(&[
                (12, "after.md"),
                (14, "unclosed.md"),
                (16, "info.md"),
                (18, "``.md"),
            ])
        );
    }

    #[test]
    fn code_spans_close_with_the_same_number_of_backticks() {
        assert_eq!(code_span_len("`a`"), 3);
        assert_eq!(code_span_len("``a`b``c"), 7);
        assert_eq!(code_span_len("```a``"), 3);
        assert_eq!(code_span_len("`a``b`"), 6);
        assert_eq!(backticks("``a"), 2);
    }

    #[test]
    fn fences() {
        let fence = |mark, len| Some(Fence { mark, len });
        assert_eq!(Fence::opened_by("```rust"), fence('`', 3));
        assert_eq!(Fence::opened_by("    ~~~~~"), fence('~', 5));
        assert_eq!(Fence::opened_by("~~~ a`b"), fence('~', 3));
        assert_eq!(Fence::opened_by("``` a`b"), None);
        assert_eq!(Fence::opened_by("``"), None);
        assert_eq!(Fence::opened_by("text"), None);
        let open = Fence { mark: '`', len: 4 };
        assert!(open.closed_by("````"));
        assert!(open.closed_by("  `````  "));
        assert!(!open.closed_by("```"));
        assert!(!open.closed_by("~~~~"));
        assert!(!open.closed_by("```` rust"));
    }

    #[test]
    fn line_endings_with_carriage_returns() {
        assert_eq!(
            found("a\r\n\r\n[b](b.md)\r\n[c]: c.md\r\n"),
            pairs(&[(3, "b.md")])
        );
        assert_eq!(found("[c]: c.md\r\n"), pairs(&[(1, "c.md")]));
    }

    #[test]
    fn urls_and_anchors_are_skipped() {
        for target in [
            "",
            "#anchor",
            "https://example.com/a.md",
            "http://example.com",
            "mailto:someone@example.com",
            "ftp://example.com",
            "git+ssh://example.com/repo",
            "//example.com/a.md",
            "x:y",
        ] {
            assert_eq!(resolve("docs/a.md", target), Target::Skipped, "{target}");
        }
    }

    #[test]
    fn paths_resolve_from_the_file_or_the_root() {
        let path = |path: &str| Target::Path(path.to_owned());
        assert_eq!(resolve("README.md", "docs/a.md"), path("docs/a.md"));
        assert_eq!(resolve("docs/a.md", "b.md"), path("docs/b.md"));
        assert_eq!(resolve("docs/a.md", "./b.md"), path("docs/b.md"));
        assert_eq!(resolve("docs/a.md", "../README.md"), path("README.md"));
        assert_eq!(resolve("docs/adr/a.md", "../../x//y.md"), path("x/y.md"));
        assert_eq!(resolve("docs/a.md", "/README.md"), path("README.md"));
        assert_eq!(resolve("docs/a.md", "/"), path(""));
        assert_eq!(resolve("docs/a.md", ".."), path(""));
        assert_eq!(resolve("docs/a.md", "adr/"), path("docs/adr"));
    }

    #[test]
    fn anchors_queries_and_schemes_end_the_path() {
        let path = |path: &str| Target::Path(path.to_owned());
        assert_eq!(resolve("docs/a.md", "b.md#part"), path("docs/b.md"));
        assert_eq!(resolve("docs/a.md", "b.png?raw=true"), path("docs/b.png"));
        assert_eq!(resolve("docs/a.md", "?query"), path("docs"));
        assert_eq!(resolve("docs/a.md", "c:d/e.md"), Target::Skipped);
        assert_eq!(resolve("docs/a.md", "c/d:e.md"), path("docs/c/d:e.md"));
    }

    #[test]
    fn too_many_dot_dots_lead_out() {
        assert_eq!(resolve("docs/a.md", "../../x.md"), Target::Outside);
        assert_eq!(resolve("a.md", "/../x.md"), Target::Outside);
    }

    #[test]
    fn percent_escapes_are_decoded() {
        assert_eq!(decode("my%20file.md"), "my file.md");
        assert_eq!(decode("%C3%A4%2f%2F"), "\u{e4}//");
        assert_eq!(decode("100%.md"), "100%.md");
        assert_eq!(decode("%zz%+1%1"), "%zz%+1%1");
        assert_eq!(decode("%FF"), "\u{fffd}");
        assert_eq!(decode("\u{e4}%41"), "\u{e4}A");
    }

    #[test]
    fn a_broken_link_is_found() {
        let text = "# Notes\n\n[gone](missing.md#part) and [kept](kept.md)\n";
        let exists = |path: &str| path == "docs/kept.md";
        assert_eq!(
            check("docs/notes.md", text, exists),
            (
                2,
                vec![
                    "docs/notes.md:3: broken link missing.md#part: docs/missing.md does not exist"
                        .to_owned()
                ]
            )
        );
    }

    #[test]
    fn a_valid_link_with_an_anchor_passes() {
        let text = "[ADR](adr/0001-a.md#decision), [top](#notes), [site](https://example.com)\n";
        let exists = |path: &str| path == "docs/adr/0001-a.md";
        assert_eq!(check("docs/notes.md", text, exists), (1, vec![]));
    }

    #[test]
    fn a_link_out_of_the_repository_is_broken() {
        assert_eq!(
            check("a.md", "[up](../outside.md)\n", |_| true),
            (
                1,
                vec![
                    "a.md:1: broken link ../outside.md: it leads out of the repository".to_owned()
                ]
            )
        );
    }

    /// A relative path of one to four parts, each a plain file or directory name.
    fn relative_path() -> impl Strategy<Value = String> {
        prop::collection::vec("[a-z0-9_-]{1,8}(\\.[a-z]{1,4})?", 1..5)
            .prop_map(|parts| parts.join("/"))
    }

    /// Lines of plain text, without anything Markdown reads as a link or code.
    fn plain_lines() -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec("[a-zA-Z0-9 .,:;!?\u{e4}-]{0,30}", 0..6)
    }

    proptest! {
        #[test]
        fn a_link_is_found_on_its_line(
            before in plain_lines(),
            after in plain_lines(),
            path in relative_path(),
            image in any::<bool>(),
        ) {
            let bang = if image { "!" } else { "" };
            let mut lines = before.clone();
            lines.push(format!("Text {bang}[text]({path}#anchor) text"));
            lines.extend(after);
            let line = before.len().saturating_add(1);
            prop_assert_eq!(found(&lines.join("\n")), vec![(line, format!("{path}#anchor"))]);
            prop_assert_eq!(resolve("README.md", &format!("{path}#anchor")), Target::Path(path));
        }

        #[test]
        fn a_link_in_code_is_never_found(
            lines in plain_lines(),
            path in relative_path(),
            fenced in any::<bool>(),
        ) {
            let link = format!("[text]({path})");
            let code = if fenced { format!("```\n{link}\n```") } else { format!("`{link}`") };
            let text = format!("{}\n{code}\n{}", lines.join("\n"), lines.join("\n"));
            prop_assert_eq!(found(&text), vec![]);
        }

        #[test]
        fn going_up_and_down_again_stays_in_place(
            path in relative_path(),
            dirs in prop::collection::vec("[a-z]{1,8}", 0..4),
        ) {
            let file = dirs.iter().fold(String::new(), |file, dir| file + dir + "/") + "a.md";
            let target = "../".repeat(dirs.len()) + &path;
            prop_assert_eq!(resolve(&file, &target), Target::Path(path));
            let too_far = format!("../{target}");
            prop_assert_eq!(resolve(&file, &too_far), Target::Outside);
        }
    }
}
