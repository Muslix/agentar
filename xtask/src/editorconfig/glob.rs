//! The globs of `.editorconfig` section names, matched against paths relative to the root.
//!
//! As in the `EditorConfig` specification: `*` stands for any characters but `/`, `**` for any
//! characters, `?` for one character but `/`, `[abc]`, `[a-z]` and `[!abc]` for one character
//! (never `/`), `{a,b}` for one of the alternatives (nested too), and `\` takes the next
//! character literally. An unclosed `[` or `{`, and braces around a single alternative, are
//! literal characters; so are number ranges such as `{1..3}`, which are not supported. A glob
//! without `/` matches the file name in any directory, a glob with `/` the path from the root
//! (a leading `/` is left out).

/// One part of a parsed glob.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    /// Exactly one character.
    One(Single),
    /// `*`: any characters but `/`.
    Star,
    /// `**`: any characters.
    DoubleStar,
    /// `{a,b}`: one of the alternatives, each a sequence of nodes.
    Alternatives(Vec<Vec<Node>>),
}

/// A node that stands for exactly one character.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Single {
    /// This character.
    Char(char),
    /// `?`: any character but `/`.
    Any,
    /// `[…]`: a character in one of the ranges (or in none of them when negated), never `/`.
    Class {
        negated: bool,
        ranges: Vec<(char, char)>,
    },
}

impl Single {
    fn accepts(&self, c: char) -> bool {
        match self {
            Self::Char(expected) => c == *expected,
            Self::Any => c != '/',
            Self::Class { negated, ranges } => {
                c != '/' && ranges.iter().any(|&(low, high)| (low..=high).contains(&c)) != *negated
            }
        }
    }
}

/// A parsed section glob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glob {
    nodes: Vec<Node>,
}

impl Glob {
    pub fn new(glob: &str) -> Self {
        let chars: Vec<char> = glob.strip_prefix('/').unwrap_or(glob).chars().collect();
        let (mut nodes, _) = sequence(&chars, false);
        if !glob.contains('/') {
            // The file name in any directory: the glob may follow any path that ends with `/`.
            let directories = vec![Node::DoubleStar, literal('/')];
            nodes.insert(0, Node::Alternatives(vec![Vec::new(), directories]));
        }
        Self { nodes }
    }

    /// Whether the glob matches `path`, relative to the root and separated by `/`.
    pub fn matches(&self, path: &str) -> bool {
        let path: Vec<char> = path.chars().collect();
        matches(&self.nodes, &path, &|rest: &[char]| rest.is_empty())
    }
}

fn literal(c: char) -> Node {
    Node::One(Single::Char(c))
}

/// Parses nodes up to the end, or in a group up to the next unnested `,` or `}`. Gives the nodes
/// and the rest, which starts with the `,` or `}` that ended them.
fn sequence(mut rest: &[char], in_group: bool) -> (Vec<Node>, &[char]) {
    let mut nodes = Vec::new();
    loop {
        rest = match rest {
            [] => break,
            [',' | '}', ..] if in_group => break,
            ['*', '*', tail @ ..] => {
                nodes.push(Node::DoubleStar);
                tail
            }
            ['*', tail @ ..] => {
                nodes.push(Node::Star);
                tail
            }
            ['?', tail @ ..] => {
                nodes.push(Node::One(Single::Any));
                tail
            }
            ['[', tail @ ..] => {
                let (class, after) = class(tail).unwrap_or((literal('['), tail));
                nodes.push(class);
                after
            }
            ['{', tail @ ..] => {
                let (group, after) = group(tail).unwrap_or_else(|| (vec![literal('{')], tail));
                nodes.extend(group);
                after
            }
            // A backslash takes the next character literally; at the end it is literal itself.
            ['\\', c, tail @ ..] | [c, tail @ ..] => {
                nodes.push(literal(*c));
                tail
            }
        };
    }
    (nodes, rest)
}

/// Parses a class after its `[`: the class and the rest after its `]`, or `None` when no `]`
/// closes it.
fn class(rest: &[char]) -> Option<(Node, &[char])> {
    let (negated, mut rest) = match rest {
        ['!', tail @ ..] => (true, tail),
        _ => (false, rest),
    };
    let mut ranges = Vec::new();
    loop {
        rest = match rest {
            [] => return None,
            [']', tail @ ..] => return Some((Node::One(Single::Class { negated, ranges }), tail)),
            [low, '-', high, tail @ ..] if *high != ']' => {
                ranges.push((*low, *high));
                tail
            }
            [c, tail @ ..] => {
                ranges.push((*c, *c));
                tail
            }
        };
    }
}

/// Parses a group after its `{`: its nodes and the rest after its `}`, or `None` when no `}`
/// closes it. Braces around a single alternative are literal.
fn group(mut rest: &[char]) -> Option<(Vec<Node>, &[char])> {
    let mut alternatives = Vec::new();
    loop {
        let (nodes, end) = sequence(rest, true);
        alternatives.push(nodes);
        rest = match end {
            [',', tail @ ..] => tail,
            ['}', tail @ ..] if alternatives.len() > 1 => {
                return Some((vec![Node::Alternatives(alternatives)], tail));
            }
            ['}', tail @ ..] => {
                let braced = [
                    vec![literal('{')],
                    alternatives.concat(),
                    vec![literal('}')],
                ];
                return Some((braced.concat(), tail));
            }
            _ => return None,
        };
    }
}

/// Whether `nodes` match a start of `path` whose remainder `then` accepts.
fn matches(nodes: &[Node], path: &[char], then: &dyn Fn(&[char]) -> bool) -> bool {
    let Some((node, next)) = nodes.split_first() else {
        return then(path);
    };
    let rest = |tail: &[char]| matches(next, tail, then);
    match node {
        Node::One(single) => path
            .split_first()
            .is_some_and(|(c, tail)| single.accepts(*c) && rest(tail)),
        Node::Star => tails(path, false).any(rest),
        Node::DoubleStar => tails(path, true).any(rest),
        Node::Alternatives(alternatives) => alternatives
            .iter()
            .any(|alternative| matches(alternative, path, &rest)),
    }
}

/// `path` and each of its tails, one character shorter each time; without `across`, the
/// characters left out must not include `/`.
fn tails(path: &[char], across: bool) -> impl Iterator<Item = &[char]> {
    std::iter::successors(Some(path), move |tail| match tail.split_first() {
        Some((c, rest)) if across || *c != '/' => Some(rest),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Checks each `(path, expected)` against `glob`.
    fn assert_matches(glob: &str, cases: &[(&str, bool)]) {
        let parsed = Glob::new(glob);
        for (path, expected) in cases {
            assert_eq!(parsed.matches(path), *expected, "{glob} on {path}");
        }
    }

    #[test]
    fn a_glob_without_slash_matches_the_file_name_in_any_directory() {
        assert_matches(
            "*",
            &[("a", true), ("a/b.rs", true), (".hidden", true), ("", true)],
        );
        assert_matches(
            "Cargo.toml",
            &[
                ("Cargo.toml", true),
                ("xtask/Cargo.toml", true),
                ("xtask/Cargo.toml.orig", false),
                ("NotCargo.toml", false),
            ],
        );
    }

    #[test]
    fn a_glob_with_slash_matches_from_the_root() {
        let fixture = "bench/fixtures/session-0.jsonl";
        assert_matches(
            fixture,
            &[
                (fixture, true),
                ("other/bench/fixtures/session-0.jsonl", false),
            ],
        );
        assert_matches(
            "/docs/*.md",
            &[
                ("docs/a.md", true),
                ("docs/adr/a.md", false),
                ("x/docs/a.md", false),
            ],
        );
    }

    #[test]
    fn stars_and_question_marks() {
        assert_matches(
            "src/*.rs",
            &[
                ("src/main.rs", true),
                ("src/a/b.rs", false),
                ("src/.rs", true),
            ],
        );
        assert_matches(
            "src/**.rs",
            &[
                ("src/main.rs", true),
                ("src/a/b.rs", true),
                ("main.rs", false),
            ],
        );
        assert_matches(
            "docs/**/*.md",
            &[("docs/adr/0001-a.md", true), ("docs/a/b/c.md", true)],
        );
        assert_matches(
            "?.md",
            &[
                ("a.md", true),
                ("ab.md", false),
                (".md", false),
                ("x/a.md", true),
            ],
        );
        assert_matches("a?b/c", &[("a/b/c", false), ("axb/c", true)]);
    }

    #[test]
    fn classes() {
        assert_matches(
            "[ab].txt",
            &[("a.txt", true), ("b.txt", true), ("c.txt", false)],
        );
        assert_matches(
            "file[0-9]",
            &[("file7", true), ("filex", false), ("file", false)],
        );
        assert_matches("[!a-c]", &[("a", false), ("d", true), ("-", true)]);
        assert_matches("a[-]b", &[("a-b", true)]);
        assert_matches("a[x-]", &[("ax", true), ("a-", true), ("ay", false)]);
        assert_matches("x[/]y", &[("x/y", false)]);
        assert_matches("x[!a]y", &[("x/y", false), ("xby", true)]);
        assert_matches("[a", &[("[a", true), ("a", false)]);
        assert_matches("[!", &[("[!", true)]);
    }

    #[test]
    fn alternatives() {
        assert_matches(
            "*.{yml,yaml,md,toml}",
            &[
                ("ci.yml", true),
                (".github/workflows/ci.yaml", true),
                ("README.md", true),
                ("Cargo.toml", true),
                ("main.rs", false),
                ("README.mdx", false),
            ],
        );
        assert_matches(
            "{Makefile,*.{mk,make}}",
            &[
                ("Makefile", true),
                ("a/rules.mk", true),
                ("x.make", true),
                ("x.m", false),
            ],
        );
        assert_matches("a{,b}", &[("a", true), ("ab", true), ("abb", false)]);
    }

    #[test]
    fn unclosed_or_single_braces_are_literal() {
        assert_matches("{single}", &[("{single}", true), ("single", false)]);
        assert_matches("{}", &[("{}", true)]);
        assert_matches("{a,b", &[("{a,b", true), ("a", false)]);
        assert_matches("{1..3}", &[("{1..3}", true), ("2", false)]);
        assert_matches("{*}.rs", &[("{x}.rs", true), ("x.rs", false)]);
    }

    #[test]
    fn a_backslash_takes_the_next_character_literally() {
        assert_matches(r"\*.md", &[("*.md", true), ("a.md", false)]);
        assert_matches(r"\{a,b\}", &[("{a,b}", true), ("a", false)]);
        assert_matches(r"a\", &[(r"a\", true)]);
    }

    proptest! {
        #[test]
        fn a_glob_without_special_characters_matches_only_itself(
            glob in "[a-z0-9._-]{1,8}(/[a-z0-9._-]{1,8}){0,3}",
            other in "[a-z0-9._-]{1,8}(/[a-z0-9._-]{1,8}){0,3}",
        ) {
            let parsed = Glob::new(&glob);
            prop_assert!(parsed.matches(&glob));
            // Without `/`, the glob is a file name and matches it in any directory too.
            let same_file = !glob.contains('/') && other.ends_with(&format!("/{glob}"));
            prop_assert_eq!(parsed.matches(&other), other == glob || same_file);
        }

        #[test]
        fn a_star_extension_matches_files_with_it_in_any_directory(
            directories in "([a-z]{1,8}/){0,3}",
            stem in "[a-z0-9_.-]{0,8}",
            extension in "[a-z]{1,4}",
        ) {
            let path = format!("{directories}{stem}.{extension}");
            let glob = format!("*.{extension}");
            prop_assert!(Glob::new(&glob).matches(&path));
            let longer = format!("*.{extension}x");
            prop_assert!(!Glob::new(&longer).matches(&path));
        }
    }
}
