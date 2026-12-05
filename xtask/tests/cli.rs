//! Runs the built `xtask` binary the way `scripts/ci.sh` does.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Runs xtask with `args` in the directory `cwd`.
fn xtask(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("the xtask binary starts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("output is UTF-8")
}

/// An empty directory of its own for each test, below cargo's scratch directory for tests.
fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("xtask-cli")
        .join(test);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes an empty Markdown file for each name into `dir`.
fn files(dir: &Path, names: &[&str]) {
    fs::create_dir_all(dir).unwrap();
    for name in names {
        fs::write(dir.join(name), "").unwrap();
    }
}

#[test]
fn a_duplicate_adr_number_is_found() {
    let cwd = scratch("duplicate");
    files(
        &cwd.join("adr"),
        &["0001-a.md", "0002-b.md", "0002-c.md", "README.md"],
    );
    let out = xtask(&cwd, &["check-adr-numbers", "adr"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-adr-numbers: ADR number 0002 is used by 0002-b.md, 0002-c.md\n\
         xtask check-adr-numbers: rename the ADR of your branch to the next free number, 0003: \
         its file name, its title and every link to it\n"
    );
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn distinct_adr_numbers_pass() {
    let cwd = scratch("distinct");
    files(
        &cwd.join("adr"),
        &["0000-template.md", "0001-a.md", "0002-b.md", "002-c.md"],
    );
    let out = xtask(&cwd, &["check-adr-numbers", "adr"]);
    assert!(out.status.success());
    assert_eq!(
        text(&out.stdout),
        "xtask check-adr-numbers: 3 numbered files in adr, each number used once\n"
    );
    assert_eq!(text(&out.stderr), "");
}

#[test]
fn the_default_directory_is_docs_adr() {
    let cwd = scratch("default");
    files(&cwd.join("docs/adr"), &["0001-a.md", "0001-b.md"]);
    let out = xtask(&cwd, &["check-adr-numbers"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).starts_with(
            "xtask check-adr-numbers: ADR number 0001 is used by 0001-a.md, 0001-b.md\n"
        )
    );
}

#[test]
fn a_missing_directory_is_an_error() {
    let cwd = scratch("missing");
    let out = xtask(&cwd, &["check-adr-numbers", "nowhere"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).starts_with("xtask check-adr-numbers: cannot read nowhere: "),
        "{}",
        text(&out.stderr)
    );
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn the_adrs_of_this_repository_have_distinct_numbers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = xtask(&root, &["check-adr-numbers"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
}

#[test]
fn help_lists_the_commands() {
    let cwd = scratch("help");
    for spelling in ["help", "--help", "-h"] {
        let out = xtask(&cwd, &[spelling]);
        assert!(out.status.success(), "{spelling}");
        let help = text(&out.stdout);
        assert!(help.contains("Usage: xtask <COMMAND>"), "{spelling}");
        assert!(help.contains("\n  changes [BASE]  "), "{spelling}");
        assert!(help.contains("\n  check-adr-numbers [DIR]  "), "{spelling}");
        assert!(
            help.contains("\n  check-editorconfig [DIR]  "),
            "{spelling}"
        );
        assert!(help.contains("\n  check-links [DIR]  "), "{spelling}");
        assert!(help.contains("\n  release-notes VERSION  "), "{spelling}");
        assert!(help.contains("\n  release-version  "), "{spelling}");
        assert_eq!(text(&out.stderr), "", "{spelling}");
    }
}

#[test]
fn a_wrong_command_line_prints_help_and_fails() {
    let cwd = scratch("usage");
    for (args, message) in [
        (&[][..], "xtask: no command given\n"),
        (&["pack"][..], "xtask: unknown command 'pack'\n"),
        (
            &["changes", "a", "b"][..],
            "xtask: too many arguments for 'changes'\n",
        ),
        (
            &["check-adr-numbers", "a", "b"][..],
            "xtask: too many arguments for 'check-adr-numbers'\n",
        ),
        (
            &["check-editorconfig", "a", "b"][..],
            "xtask: too many arguments for 'check-editorconfig'\n",
        ),
        (
            &["check-links", "a", "b"][..],
            "xtask: too many arguments for 'check-links'\n",
        ),
        (
            &["release-notes"][..],
            "xtask: the version is missing for 'release-notes'\n",
        ),
        (
            &["release-notes", "next"][..],
            "xtask: 'next' is not a version, write X.Y.Z or vX.Y.Z\n",
        ),
        (
            &["release-version", "minor"][..],
            "xtask: too many arguments for 'release-version'\n",
        ),
    ] {
        let out = xtask(&cwd, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with(message), "{stderr}");
        assert!(stderr.contains("Usage: xtask <COMMAND>"), "{stderr}");
        assert_eq!(text(&out.stdout), "", "{args:?}");
    }
}

/// The `.editorconfig` of the test repositories, with the rules of this repository.
const EDITORCONFIG: &str = "root = true\n\n[*]\ncharset = utf-8\nend_of_line = lf\n\
    insert_final_newline = true\ntrim_trailing_whitespace = true\nindent_style = space\n\n\
    [*.md]\ntrim_trailing_whitespace = false\n";

const GITATTRIBUTES: &str = "* text=auto eol=lf\n*.png binary\n";

/// Runs git in `dir` without the configuration of the machine; the test fails when git does.
fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(args)
        .output()
        .expect("git starts");
    assert!(out.status.success(), "git {args:?}: {}", text(&out.stderr));
}

/// A git repository of its own for each test, with `.editorconfig`, `.gitattributes` and
/// `files`, all of them tracked.
fn repo(test: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let dir = scratch(test);
    git(&dir, &["init", "--quiet"]);
    fs::write(dir.join(".editorconfig"), EDITORCONFIG).unwrap();
    fs::write(dir.join(".gitattributes"), GITATTRIBUTES).unwrap();
    for (path, content) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    git(&dir, &["add", "--all"]);
    dir
}

#[test]
fn a_clean_repository_passes() {
    let dir = repo(
        "editorconfig-clean",
        &[
            (
                "src/main.rs",
                "fn main() {\n    println!(\"\u{e4}\");\n}\n".as_bytes(),
            ),
            (
                "README.md",
                b"# Title\n\nA hard line break  \nin Markdown.\n",
            ),
            ("logo.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"),
            ("empty.txt", b""),
        ],
    );
    // A file that git does not track is not checked.
    fs::write(dir.join("untracked.rs"), "\tuntracked \r\n").unwrap();
    let summary =
        "xtask check-editorconfig: 5 text files keep to .editorconfig (1 binary skipped)\n";
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(text(&out.stderr), "");
    assert_eq!(text(&out.stdout), summary);
    assert!(out.status.success());
    let out = xtask(
        dir.parent().unwrap(),
        &["check-editorconfig", "editorconfig-clean"],
    );
    assert_eq!(text(&out.stdout), summary);
}

#[test]
fn each_violation_is_found() {
    let dir = repo(
        "editorconfig-violations",
        &[
            ("bom.txt", b"\xEF\xBB\xBFtext\n"),
            ("crlf.txt", b"one\r\ntwo\r\n"),
            ("latin1.txt", b"caf\xE9\n"),
            ("no-newline.txt", b"text"),
            ("nul.dat", b"a\x00b\n"),
            ("src/tab.rs", b"fn f() {\n\tg();\n}\n"),
            ("trailing.toml", b"[a]\nb = 1 \n"),
        ],
    );
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-editorconfig: bom.txt: starts with a byte order mark, remove it\n\
         xtask check-editorconfig: crlf.txt:1: carriage return, end lines with LF only\n\
         xtask check-editorconfig: latin1.txt:1: not valid UTF-8\n\
         xtask check-editorconfig: no-newline.txt: no line feed at the end of the file\n\
         xtask check-editorconfig: nul.dat: has a NUL byte, mark it as binary in .gitattributes\n\
         xtask check-editorconfig: src/tab.rs:2: tab in the indentation, indent with spaces\n\
         xtask check-editorconfig: trailing.toml:2: whitespace at the end of the line\n"
    );
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn root_true_is_required() {
    let dir = repo("editorconfig-root", &[]);
    fs::write(dir.join(".editorconfig"), "[*]\nend_of_line = lf\n").unwrap();
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-editorconfig: .editorconfig: 'root = true' is missing at the top\n"
    );
}

#[test]
fn editorconfig_and_gitattributes_must_exist() {
    let dir = repo("editorconfig-missing", &[]);
    fs::remove_file(dir.join(".editorconfig")).unwrap();
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("xtask check-editorconfig: cannot read .editorconfig: "),
        "{stderr}"
    );
    fs::remove_file(dir.join(".gitattributes")).unwrap();
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-editorconfig: .gitattributes is missing\n"
    );
}

#[cfg(unix)]
#[test]
fn only_regular_files_are_read() {
    let dir = repo(
        "editorconfig-regular",
        &[("deleted.txt", b"bad \n"), ("kept.txt", b"good\n")],
    );
    fs::remove_file(dir.join("deleted.txt")).unwrap();
    // Read through, the link would fail: it points nowhere.
    std::os::unix::fs::symlink("nowhere", dir.join("link.txt")).unwrap();
    git(&dir, &["add", "link.txt"]);
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(text(&out.stderr), "");
    assert_eq!(
        text(&out.stdout),
        "xtask check-editorconfig: 3 text files keep to .editorconfig (0 binary skipped)\n"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_path_that_is_not_utf8_is_an_error() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let dir = repo("editorconfig-not-utf8", &[]);
    fs::write(dir.join(OsStr::from_bytes(b"bad-\xFF.txt")), "text\n").unwrap();
    git(&dir, &["add", "--all"]);
    let out = xtask(&dir, &["check-editorconfig"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-editorconfig: bad-\u{fffd}.txt: the path is not UTF-8, rename it\n"
    );
}

#[test]
fn outside_a_git_repository_is_an_error() {
    let dir = scratch("editorconfig-no-git");
    fs::write(dir.join(".editorconfig"), EDITORCONFIG).unwrap();
    fs::write(dir.join(".gitattributes"), GITATTRIBUTES).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&dir)
        // Keeps git from finding a repository around the scratch directory.
        .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
        .arg("check-editorconfig")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with(
            "xtask check-editorconfig: git ls-files -z failed: fatal: not a git repository"
        ),
        "{stderr}"
    );
}

#[test]
fn without_git_it_is_an_error() {
    let dir = repo("editorconfig-no-git-command", &[]);
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&dir)
        // A directory without git in it.
        .env("PATH", &dir)
        .arg("check-editorconfig")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("xtask check-editorconfig: cannot run git ls-files -z: "),
        "{stderr}"
    );
}

#[test]
fn the_files_of_this_repository_keep_to_editorconfig() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = xtask(&root, &["check-editorconfig"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
}

#[test]
fn a_broken_link_is_found() {
    let dir = repo(
        "links-broken",
        &[
            (
                "README.md",
                b"# Title\n\nSee [the notes](docs/notes.md#top) and [gone](docs/gone.md).\n",
            ),
            (
                "docs/notes.md",
                b"[Back](../README.md#title) ![logo](img/logo.png)\n\n[up]: ../../outside.md\n",
            ),
            ("notes.txt", b"[not Markdown](nowhere.md)\n"),
        ],
    );
    // A file that git does not track is not checked.
    fs::write(dir.join("untracked.md"), "[untracked](nowhere.md)\n").unwrap();
    let out = xtask(&dir, &["check-links"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-links: README.md:3: broken link docs/gone.md: \
         docs/gone.md does not exist\n\
         xtask check-links: docs/notes.md:1: broken link img/logo.png: \
         docs/img/logo.png does not exist\n\
         xtask check-links: docs/notes.md:3: broken link ../../outside.md: \
         it leads out of the repository\n"
    );
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn valid_links_with_anchors_pass() {
    let dir = repo(
        "links-valid",
        &[
            (
                "README.md",
                b"[Notes](docs/notes.md#top), [site](https://example.com), \
                  [mail](mailto:someone@example.com), [here](#title)\n",
            ),
            (
                "docs/notes.md",
                b"# Top\n\n[Back](../README.md#title) ![logo](/img/logo.png) [docs](./)\n",
            ),
            ("img/logo.png", b"\x89PNG\r\n\x1a\n\x00"),
        ],
    );
    let summary = "xtask check-links: 4 relative links in 2 Markdown files, none broken\n";
    let out = xtask(&dir, &["check-links"]);
    assert_eq!(text(&out.stderr), "");
    assert_eq!(text(&out.stdout), summary);
    assert!(out.status.success());
    let out = xtask(dir.parent().unwrap(), &["check-links", "links-valid"]);
    assert_eq!(text(&out.stdout), summary);
}

#[test]
fn the_markdown_links_of_this_repository_lead_somewhere() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = xtask(&root, &["check-links"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
}

/// Commits what is staged in `dir`, with an author of its own.
fn commit(dir: &Path, message: &str) {
    git(
        dir,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--quiet",
            "--allow-empty",
            "--message",
            message,
        ],
    );
}

/// Writes `files` into `dir` (appending a line to those that exist) and commits all of them.
fn change(dir: &Path, files: &[&str]) {
    for path in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut content = fs::read(&path).unwrap_or_default();
        content.extend_from_slice(b"changed\n");
        fs::write(path, content).unwrap();
    }
    git(dir, &["add", "--all"]);
    commit(dir, "change");
}

/// A git repository with one commit on the branch `base` and the branch `topic` checked out on
/// top of it with a commit that changes `files`.
fn topic(test: &str, files: &[&str]) -> PathBuf {
    let dir = scratch(test);
    git(&dir, &["init", "--quiet"]);
    change(&dir, &["README.md", "docs/notes.md", "src/main.rs"]);
    git(&dir, &["branch", "base"]);
    git(&dir, &["checkout", "--quiet", "-b", "topic"]);
    change(&dir, files);
    dir
}

/// Runs `xtask changes` with `args` in `dir`: it must succeed and print exactly `code=<code>`
/// to standard output. Gives what it printed to standard error.
fn changes(dir: &Path, args: &[&str], code: bool) -> String {
    let out = xtask(dir, &[&["changes"][..], args].concat());
    let stderr = text(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(text(&out.stdout), format!("code={code}\n"), "{stderr}");
    stderr
}

#[test]
fn a_documentation_only_change_skips_the_heavy_checks() {
    let dir = topic(
        "changes-docs",
        &[
            "LICENSE-APACHE",
            "LICENSE-MIT",
            "docs/notes.md",
            "docs/adr/0001-a.md",
        ],
    );
    assert_eq!(
        changes(&dir, &["base"], false),
        "xtask changes: 4 file(s) changed since base, documentation only: \
         the heavy checks are skipped\n"
    );
}

#[test]
fn a_code_change_runs_every_check() {
    let dir = topic("changes-code", &["docs/notes.md", "src/main.rs"]);
    assert_eq!(
        changes(&dir, &["base"], true),
        "xtask changes: 2 file(s) changed since base, src/main.rs is not documentation: \
         every check runs\n"
    );
}

#[test]
fn a_change_to_the_readme_runs_every_check() {
    // The acceptance checks the benchmark block of the README (ADR 0027).
    let dir = topic("changes-readme", &["docs/notes.md", "README.md"]);
    assert_eq!(
        changes(&dir, &["base"], true),
        "xtask changes: 2 file(s) changed since base, README.md is not documentation: \
         every check runs\n"
    );
}

#[test]
fn a_code_file_moved_into_docs_runs_every_check() {
    let dir = topic("changes-moved", &[]);
    git(&dir, &["mv", "src/main.rs", "docs/main.md"]);
    commit(&dir, "move");
    assert_eq!(
        changes(&dir, &["base"], true),
        "xtask changes: 2 file(s) changed since base, src/main.rs is not documentation: \
         every check runs\n"
    );
}

#[test]
fn only_the_changes_of_the_branch_count() {
    let dir = topic("changes-diverged", &["docs/notes.md"]);
    // The base goes on with code after the branch left it.
    git(&dir, &["checkout", "--quiet", "base"]);
    change(&dir, &["src/main.rs"]);
    git(&dir, &["checkout", "--quiet", "topic"]);
    assert_eq!(
        changes(&dir, &["base"], false),
        "xtask changes: 1 file(s) changed since base, documentation only: \
         the heavy checks are skipped\n"
    );
}

#[test]
fn no_change_runs_every_check() {
    let dir = topic("changes-none", &[]);
    assert_eq!(
        changes(&dir, &["base"], true),
        "xtask changes: nothing changed since base: every check runs\n"
    );
}

#[test]
fn a_missing_base_runs_every_check() {
    let dir = topic("changes-no-base", &["docs/notes.md"]);
    // A push to main: the workflow passes an empty base.
    for args in [&[][..], &[""][..]] {
        assert_eq!(
            changes(&dir, args, true),
            "xtask changes: no base given: every check runs\n"
        );
    }
}

#[test]
fn an_unknown_base_runs_every_check() {
    let dir = topic("changes-unknown-base", &["docs/notes.md"]);
    let stderr = changes(&dir, &["origin/gone"], true);
    assert!(
        stderr.starts_with(
            "xtask changes: git diff --name-only --no-renames -z --end-of-options \
             origin/gone...HEAD -- failed: "
        ),
        "{stderr}"
    );
    assert!(stderr.ends_with(": every check runs\n"), "{stderr}");
    // A base that looks like an option stays a revision.
    let stderr = changes(&dir, &["--output=written"], true);
    assert!(stderr.ends_with(": every check runs\n"), "{stderr}");
    assert!(!dir.join("written...HEAD").exists());
}

/// A git repository of its own for each test, with one commit for each of `messages`, oldest
/// first.
fn history(test: &str, messages: &[&str]) -> PathBuf {
    let dir = scratch(test);
    git(&dir, &["init", "--quiet"]);
    for message in messages {
        commit(&dir, message);
    }
    dir
}

/// Merges `branch` into the branch checked out in `dir` with a merge commit.
fn merge(dir: &Path, branch: &str, message: &str) {
    git(
        dir,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "merge",
            "--quiet",
            "--no-ff",
            "--message",
            message,
            branch,
        ],
    );
}

/// Runs a release helper with `args` in `dir`: it must succeed. Gives what it printed to
/// standard output and to standard error.
fn release(dir: &Path, args: &[&str]) -> (String, String) {
    let out = xtask(dir, args);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "{stderr}");
    (stdout, stderr)
}

/// Runs a release helper with `args` in `dir`: it must fail with `error` alone.
fn release_fails(dir: &Path, args: &[&str], error: &str) {
    let out = xtask(dir, args);
    assert_eq!(text(&out.stderr), error);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "");
}

/// `release-version` in `dir` must print `version` and give `reason`.
fn proposes(dir: &Path, version: &str, reason: &str) {
    assert_eq!(
        release(dir, &["release-version"]),
        (
            format!("{version}\n"),
            format!("xtask release-version: {reason}\n")
        )
    );
}

#[test]
fn without_a_release_tag_the_first_version_is_0_1_0() {
    let dir = history("release-first", &["feat!: a", "fix: b"]);
    // Neither a pre-release nor another tag is a release.
    git(&dir, &["tag", "v1.0.0-rc.1"]);
    git(&dir, &["tag", "latest"]);
    proposes(
        &dir,
        "0.1.0",
        "no release tag vX.Y.Z reachable from HEAD: the first version is 0.1.0",
    );
}

#[test]
fn the_next_version_follows_the_commits_since_the_last_release() {
    let dir = history("release-next", &["feat!: before the release"]);
    git(&dir, &["tag", "v0.9.0"]);
    git(&dir, &["tag", "v1.2.3"]);
    // A release on another branch is not reachable from HEAD.
    git(&dir, &["checkout", "--quiet", "-b", "side"]);
    commit(&dir, "feat: on the side");
    git(&dir, &["tag", "v5.0.0"]);
    git(&dir, &["checkout", "--quiet", "-"]);
    commit(&dir, "docs: a");
    proposes(
        &dir,
        "1.2.4",
        "since v1.2.3: 1 commit(s), 1 change(s): 0 breaking, 0 feat, 0 fix, 1 other: patch",
    );
    commit(&dir, "fix(cli): b");
    proposes(
        &dir,
        "1.2.4",
        "since v1.2.3: 2 commit(s), 2 change(s): 0 breaking, 0 feat, 1 fix, 1 other: patch",
    );
    // A squash merge: the subject is the pull request, the body lists its commits.
    commit(&dir, "LP-7: Squashed (#7)\n\n* feat: c\n\n* test: d\n");
    proposes(
        &dir,
        "1.3.0",
        "since v1.2.3: 3 commit(s), 4 change(s): 0 breaking, 1 feat, 1 fix, 2 other: minor",
    );
    commit(&dir, "refactor: e\n\nBREAKING CHANGE: f is gone");
    proposes(
        &dir,
        "2.0.0",
        "since v1.2.3: 4 commit(s), 5 change(s): 1 breaking, 1 feat, 1 fix, 2 other: major",
    );
}

#[test]
fn before_1_0_0_a_breaking_change_raises_the_minor_number() {
    let dir = history("release-before-1", &["chore: start"]);
    git(&dir, &["tag", "v0.4.1"]);
    commit(&dir, "feat(format)!: version 2");
    proposes(
        &dir,
        "0.5.0",
        "since v0.4.1: 1 commit(s), 1 change(s): 1 breaking, 0 feat, 0 fix, 0 other: \
         minor (breaking before 1.0.0)",
    );
}

#[test]
fn merge_commits_do_not_count_the_commits_they_bring_in_do() {
    let dir = history("release-merge", &["chore: start"]);
    git(&dir, &["tag", "v1.0.0"]);
    git(&dir, &["checkout", "--quiet", "-b", "topic"]);
    commit(&dir, "fix: on the branch");
    git(&dir, &["checkout", "--quiet", "-"]);
    commit(&dir, "docs: on the base");
    merge(&dir, "topic", "feat: a merge commit that would be minor");
    proposes(
        &dir,
        "1.0.1",
        "since v1.0.0: 2 commit(s), 2 change(s): 0 breaking, 0 feat, 1 fix, 1 other: patch",
    );
}

#[test]
fn no_commit_since_the_last_release_is_an_error() {
    let dir = history("release-nothing", &["feat: a"]);
    git(&dir, &["tag", "v0.1.0"]);
    release_fails(
        &dir,
        &["release-version"],
        "xtask release-version: no changes since v0.1.0: nothing to release\n",
    );
    release_fails(
        &dir,
        &["release-notes", "0.2.0"],
        "xtask release-notes: no changes since v0.1.0 up to HEAD: nothing to write\n",
    );
}

#[test]
fn the_release_notes_group_the_changes_since_the_release_before() {
    let dir = history("release-notes", &["feat: before the first release"]);
    git(&dir, &["tag", "v0.1.0"]);
    commit(
        &dir,
        "fix(cli): exit status 2\n\nBREAKING CHANGE: scripts must check it",
    );
    commit(
        &dir,
        "LP-23: Release helpers (#17)\n\n* feat: release-version\n\n* docs: ADR 0009\n",
    );
    commit(&dir, "Update the README");
    let notes = "## Breaking changes\n\n- **cli:** exit status 2\n\n\
                 ## Features\n\n- release-version\n\n\
                 ## Documentation\n\n- ADR 0009\n\n\
                 ## Other changes\n\n- Update the README\n";
    let counts = "3 commit(s), 4 change(s): 1 breaking, 1 feat, 0 fix, 2 other";
    for spelling in ["0.2.0", "v0.2.0"] {
        assert_eq!(
            release(&dir, &["release-notes", spelling]),
            (
                notes.to_owned(),
                format!("xtask release-notes: 0.2.0, since v0.1.0 up to HEAD: {counts}\n")
            )
        );
    }
    // Once the release is tagged, its notes end at the tag, also an annotated one.
    git(
        &dir,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "tag",
            "--annotate",
            "--message",
            "Release 0.2.0",
            "v0.2.0",
        ],
    );
    commit(&dir, "feat: after the release");
    assert_eq!(
        release(&dir, &["release-notes", "0.2.0"]),
        (
            notes.to_owned(),
            format!("xtask release-notes: 0.2.0, since v0.1.0 up to v0.2.0: {counts}\n")
        )
    );
    assert_eq!(
        release(&dir, &["release-notes", "0.1.0"]),
        (
            "## Features\n\n- before the first release\n".to_owned(),
            "xtask release-notes: 0.1.0, since the first commit up to v0.1.0: 1 commit(s), \
             1 change(s): 0 breaking, 1 feat, 0 fix, 0 other\n"
                .to_owned()
        )
    );
    assert_eq!(
        release(&dir, &["release-notes", "0.3.0"]).0,
        "## Features\n\n- after the release\n"
    );
}

#[test]
fn release_notes_need_a_version_above_the_last_release() {
    let dir = history("release-notes-below", &["feat: a"]);
    git(&dir, &["tag", "v0.2.0"]);
    commit(&dir, "fix: b");
    release_fails(
        &dir,
        &["release-notes", "0.1.5"],
        "xtask release-notes: 0.1.5 is below the release v0.2.0: give the version of a \
         release tag or a new one above the last release\n",
    );
}

#[test]
fn release_helpers_need_a_git_repository() {
    let dir = scratch("release-no-git");
    for (args, failed) in [
        (
            &["release-version"][..],
            "git tag --list --merged HEAD failed",
        ),
        (&["release-notes", "0.1.0"][..], "git tag --list failed"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&dir)
            // Keeps git from finding a repository around the scratch directory.
            .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(
            stderr.starts_with(&format!("xtask {}: {failed}: fatal: ", args[0])),
            "{stderr}"
        );
        assert_eq!(text(&out.stdout), "");
    }
}

#[test]
fn a_version_is_proposed_for_this_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = xtask(&root, &["release-version"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    // Right after a release is tagged at HEAD there is nothing to propose.
    if out.status.code() == Some(1) {
        assert!(stderr.ends_with(": nothing to release\n"), "{stderr}");
        return;
    }
    assert!(out.status.success(), "{stderr}");
    let version = stdout.strip_suffix('\n').unwrap();
    let parts: Vec<&str> = version.split('.').collect();
    assert_eq!(parts.len(), 3, "{stdout}");
    assert!(
        parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())),
        "{stdout}"
    );
}
