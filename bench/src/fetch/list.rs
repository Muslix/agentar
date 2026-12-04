//! The list of a test set (`bench/testsets/<name>.csv`) and its lock file: parsing, checks and
//! the text of a new lock file. Pure: no files, no network.

use std::collections::{BTreeMap, BTreeSet};

/// The first line of every list.
pub const HEADER: &str = "path,url,source,license,format,size_bytes,sha256,retrieved_at";

/// One file of a test set, as the list names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Target below `testdata/<name>/`, relative, `/` between the parts.
    pub path: String,
    /// Where to download it from.
    pub url: String,
    /// SHA-256 of the file as published, 64 lowercase hex digits.
    pub sha256: String,
}

/// The entries of a list, in its order. Every line has the eight fields of [`HEADER`] (no
/// quoting), a safe relative path that no other line has, a URL and a SHA-256.
pub fn parse_list(text: &str) -> Result<Vec<Entry>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(format!("first line must be '{HEADER}'"));
    }
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    for (number, line) in (2..).zip(lines) {
        let entry = parse_entry(line).map_err(|err| format!("line {number}: {err}"))?;
        if !seen.insert(entry.path.clone()) {
            return Err(format!("line {number}: path listed twice"));
        }
        entries.push(entry);
    }
    Ok(entries)
}

fn parse_entry(line: &str) -> Result<Entry, String> {
    let fields: Vec<&str> = line.split(',').collect();
    let [path, url, _, _, _, _, sha256, _] = fields.as_slice() else {
        return Err(format!("expected 8 fields, got {}", fields.len()));
    };
    check_path(path)?;
    if url.is_empty() {
        return Err("empty url".to_owned());
    }
    check_sha256(sha256)?;
    Ok(Entry {
        path: (*path).to_owned(),
        url: (*url).to_owned(),
        sha256: (*sha256).to_owned(),
    })
}

/// A path below the test set directory: parts of letters, digits, `.`, `_`, `@` and `-`,
/// joined by `/`, none of them empty, `.` or `..`. Such a path can neither leave the directory
/// nor break a line of the lock file.
fn check_path(path: &str) -> Result<(), String> {
    let safe = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._@-".contains(&b))
    };
    if path.split('/').all(safe) {
        Ok(())
    } else {
        Err(format!("unsafe path '{path}'"))
    }
}

fn check_sha256(hash: &str) -> Result<(), String> {
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    if hash.len() == 64 && hash.bytes().all(hex) {
        Ok(())
    } else {
        Err(format!("bad sha256 '{hash}'"))
    }
}

/// The lock file of a list: one line `<sha256>  <path>` per file, sorted by path, as
/// `sha256sum` writes and checks it from inside the test set directory.
pub fn render_lock(entries: &[Entry]) -> String {
    let locked: BTreeMap<&str, &str> = entries
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha256.as_str()))
        .collect();
    let mut text = String::new();
    for (path, hash) in locked {
        text.push_str(hash);
        text.push_str("  ");
        text.push_str(path);
        text.push('\n');
    }
    text
}

/// The files of a lock file, path to SHA-256.
pub fn parse_lock(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut locked = BTreeMap::new();
    for (number, line) in (1..).zip(text.lines()) {
        let (hash, path) = line
            .split_once("  ")
            .ok_or_else(|| format!("line {number}: expected '<sha256>  <path>'"))?;
        check_sha256(hash)
            .and_then(|()| check_path(path))
            .map_err(|err| format!("line {number}: {err}"))?;
        if locked.insert(path.to_owned(), hash.to_owned()).is_some() {
            return Err(format!("line {number}: path listed twice"));
        }
    }
    Ok(locked)
}

/// The paths on which list and lock file disagree: missing in one of them or with another
/// SHA-256. Sorted, each once.
pub fn differences(entries: &[Entry], locked: &BTreeMap<String, String>) -> Vec<String> {
    let listed: BTreeMap<&str, &str> = entries
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha256.as_str()))
        .collect();
    let mut paths: BTreeSet<&str> = listed.keys().copied().collect();
    paths.extend(locked.keys().map(String::as_str));
    paths
        .into_iter()
        .filter(|path| listed.get(path).copied() != locked.get(*path).map(String::as_str))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn row(path: &str, sha256: &str) -> String {
        format!(
            "{path},https://example.org/{path},https://example.org,MIT,x-jsonl,1,{sha256},2026-12-04"
        )
    }

    fn list(rows: &[String]) -> String {
        let mut text = format!("{HEADER}\n");
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        text
    }

    fn entry(path: &str, sha256: &str) -> Entry {
        Entry {
            path: path.to_owned(),
            url: format!("https://example.org/{path}"),
            sha256: sha256.to_owned(),
        }
    }

    #[test]
    fn a_list_gives_its_entries_in_order() {
        let text = list(&[row("b/x.jsonl", A), row("a/y@2.jsonl", B)]);
        let expected = vec![entry("b/x.jsonl", A), entry("a/y@2.jsonl", B)];
        assert_eq!(parse_list(&text), Ok(expected));
        assert_eq!(parse_list(&list(&[])), Ok(vec![]));
    }

    #[test]
    fn a_list_needs_the_header() {
        let err = Err(format!("first line must be '{HEADER}'"));
        assert_eq!(parse_list(""), err);
        assert_eq!(parse_list(&row("a.jsonl", A)), err);
    }

    #[test]
    fn bad_lines_are_named() {
        let cases = [
            (
                row("a.jsonl", A).replace(",MIT", ""),
                "expected 8 fields, got 7",
            ),
            (
                format!("\"a,b\",{}", row("a.jsonl", A)),
                "expected 8 fields, got 10",
            ),
            (row("a.jsonl", "A"), "bad sha256 'A'"),
            (
                row("a.jsonl", &A.replace('a', "g")),
                &format!("bad sha256 '{}'", A.replace('a', "g")),
            ),
            (
                row("a.jsonl", A).replace("https://example.org/a.jsonl", ""),
                "empty url",
            ),
        ];
        for (line, err) in cases {
            assert_eq!(
                parse_list(&list(&[row("ok.jsonl", B), line])),
                Err(format!("line 3: {err}"))
            );
        }
    }

    #[test]
    fn unsafe_paths_are_refused() {
        for path in [
            "", "/a", "a/", "a//b", ".", "a/./b", "..", "../a", "a/../b", "a b", "a\\b", "ä",
        ] {
            assert_eq!(
                parse_list(&list(&[row(path, A)])),
                Err(format!("line 2: unsafe path '{path}'")),
                "{path}"
            );
        }
        assert!(parse_list(&list(&[row(".hidden/..x/a-b_c.jsonl", A)])).is_ok());
    }

    #[test]
    fn a_path_listed_twice_is_an_error() {
        let text = list(&[row("a.jsonl", A), row("b.jsonl", A), row("a.jsonl", B)]);
        assert_eq!(
            parse_list(&text),
            Err("line 4: path listed twice".to_owned())
        );
    }

    #[test]
    fn the_lock_file_is_sorted_by_path_in_sha256sum_format() {
        let lock = render_lock(&[entry("b/x.jsonl", A), entry("a.jsonl", B)]);
        assert_eq!(lock, format!("{B}  a.jsonl\n{A}  b/x.jsonl\n"));
        assert_eq!(render_lock(&[]), "");
    }

    #[test]
    fn bad_lock_lines_are_named() {
        let cases = [
            (format!("{A} a.jsonl"), "expected '<sha256>  <path>'"),
            ("x  a.jsonl".to_owned(), "bad sha256 'x'"),
            (format!("{A}  ../a.jsonl"), "unsafe path '../a.jsonl'"),
            (format!("{B}  ok.jsonl"), "path listed twice"),
        ];
        for (line, err) in cases {
            let text = format!("{B}  ok.jsonl\n{line}\n");
            assert_eq!(parse_lock(&text), Err(format!("line 2: {err}")));
        }
    }

    #[test]
    fn differences_name_every_path_that_does_not_match() {
        let entries = [
            entry("same", A),
            entry("other-hash", A),
            entry("only-list", A),
        ];
        let lock = format!("{A}  same\n{B}  other-hash\n{A}  only-lock\n");
        let locked = parse_lock(&lock).expect("a valid lock file");
        assert_eq!(
            differences(&entries, &locked),
            ["only-list", "only-lock", "other-hash"]
        );
        let lock = render_lock(&entries);
        let none: [&str; 0] = [];
        assert_eq!(
            differences(&entries, &parse_lock(&lock).expect("valid")),
            none
        );
    }

    fn entries() -> impl Strategy<Value = Vec<Entry>> {
        let path = "[a-z0-9._@-]{1,8}(/[a-z0-9._@-]{1,8}){0,3}"
            .prop_filter("no . or .. parts", |path| check_path(path).is_ok());
        let hash = "[0-9a-f]{64}";
        proptest::collection::btree_map(path, hash, 0..20).prop_map(|files| {
            files
                .into_iter()
                .rev()
                .map(|(path, hash)| entry(&path, &hash))
                .collect()
        })
    }

    proptest! {
        #[test]
        fn a_written_lock_file_reads_back_and_matches_its_list(entries in entries()) {
            let lock = render_lock(&entries);
            let locked = parse_lock(&lock).expect("a written lock file is valid");
            prop_assert_eq!(locked.len(), entries.len());
            prop_assert!(differences(&entries, &locked).is_empty());
            let text = list(&entries.iter().map(|e| row(&e.path, &e.sha256)).collect::<Vec<_>>());
            prop_assert_eq!(parse_list(&text).expect("a valid list"), entries);
        }
    }
}
