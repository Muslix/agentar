//! `bench fetch` against a local HTTP server, run through the built binary: no network.
//!
//! Every test makes a scratch repository root with a list `bench/testsets/demo.csv` whose URLs
//! point to a server on 127.0.0.1 that answers from a fixed set of invented files. curl must be
//! on `PATH`, as for a user.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;

const HEADER: &str = "path,url,source,license,format,size_bytes,sha256,retrieved_at";
const ONE: &[u8] = b"{\"type\":\"user\",\"text\":\"invented\"}\n";
const ONE_SHA: &str = "c1c898b99beca91889953ac0433450cf20a5d5648a53c12ca5dccb393685a2a7";
const TWO: &[u8] = b"{\"role\":\"tool\"}\n{\"role\":\"assistant\"}";
const TWO_SHA: &str = "87f7ee3c7849a637193403b00d7c7e9530426172c9a95fe2373625bab9ba214f";

/// Serves `files` (URL path to body) on a free port of 127.0.0.1 until the test ends; any other
/// path is 404. Returns the base URL.
fn serve(files: &[(&str, &[u8])]) -> String {
    let files: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, body)| ((*path).to_owned(), body.to_vec()))
        .collect();
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let base = format!("http://{}", listener.local_addr().expect("an address"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            answer(stream.expect("a connection"), &files);
        }
    });
    base
}

fn answer(mut stream: TcpStream, files: &BTreeMap<String, Vec<u8>>) {
    let mut reader = BufReader::new(stream.try_clone().expect("a second handle"));
    let mut request = String::new();
    reader.read_line(&mut request).expect("a request line");
    let mut header = String::new();
    while reader.read_line(&mut header).expect("a header line") > 2 {
        header.clear();
    }
    let path = request.split_whitespace().nth(1).unwrap_or_default();
    let (status, body) = match files.get(path) {
        Some(body) => ("200 OK", body.as_slice()),
        None => ("404 Not Found", &b"not found"[..]),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).expect("the head");
    stream.write_all(body).expect("the body");
}

/// A scratch repository root for one test, removed again at the end.
struct Root(PathBuf);

impl Root {
    fn new(test: &str) -> Self {
        let name = format!("fetch-{}-{test}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("bench/testsets")).expect("scratch root");
        Self(path)
    }

    /// Writes `bench/testsets/demo.csv` with one line per `(path, URL, SHA-256)`.
    fn list(&self, files: &[(&str, &str, &str)]) {
        let rows: Vec<String> = files
            .iter()
            .map(|(path, url, sha)| {
                format!("{path},{url},https://example.org,MIT,demo-jsonl,1,{sha},2026-12-04\n")
            })
            .collect();
        let text = format!("{HEADER}\n{}", rows.concat());
        self.write("bench/testsets/demo.csv", text.as_bytes());
    }

    /// The usual list: `one.jsonl` and `deep/er/two.jsonl` from `base`.
    fn demo_list(&self, base: &str) {
        self.list(&[
            ("one.jsonl", &format!("{base}/files/one"), ONE_SHA),
            ("deep/er/two.jsonl", &format!("{base}/files/two"), TWO_SHA),
        ]);
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("parent directory");
        fs::write(path, bytes).expect("scratch file");
    }

    fn read(&self, relative: &str) -> Option<Vec<u8>> {
        fs::read(self.0.join(relative)).ok()
    }

    /// `bench fetch <testset>` run from this root; curl ignores any proxy.
    fn command(&self, testset: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_bench"));
        command
            .args(["fetch", testset])
            .current_dir(&self.0)
            .env("no_proxy", "*");
        command
    }

    fn fetch(&self, testset: &str) -> Output {
        self.command(testset)
            .output()
            .expect("the bench binary starts")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("output is UTF-8")
}

/// Standard output of a successful run.
fn success(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    text(&out.stdout)
}

/// Standard error of a failed run.
fn failure(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    text(&out.stderr)
}

const LOCK: &str =
    "87f7ee3c7849a637193403b00d7c7e9530426172c9a95fe2373625bab9ba214f  deep/er/two.jsonl
c1c898b99beca91889953ac0433450cf20a5d5648a53c12ca5dccb393685a2a7  one.jsonl
";

#[test]
fn the_invented_files_have_the_listed_checksums() {
    let root = Root::new("checksums");
    root.write("one", ONE);
    root.write("two", TWO);
    let out = Command::new("sha256sum")
        .args(["one", "two"])
        .current_dir(&root.0)
        .output()
        .expect("sha256sum starts");
    assert_eq!(
        text(&out.stdout),
        format!("{ONE_SHA}  one\n{TWO_SHA}  two\n")
    );
}

#[test]
fn first_run_downloads_checks_and_writes_the_lock_file() {
    let root = Root::new("first");
    root.demo_list(&serve(&[("/files/one", ONE), ("/files/two", TWO)]));
    let out = success(&root.fetch("demo"));
    assert_eq!(
        out,
        "fetched one.jsonl\nfetched deep/er/two.jsonl\n\
         demo: 2 files in testdata/demo match bench/testsets/demo.csv (2 fetched, 0 present)\n\
         wrote bench/testsets/demo.lock\n"
    );
    assert_eq!(root.read("testdata/demo/one.jsonl").as_deref(), Some(ONE));
    assert_eq!(
        root.read("testdata/demo/deep/er/two.jsonl").as_deref(),
        Some(TWO)
    );
    assert_eq!(
        root.read("bench/testsets/demo.lock").as_deref(),
        Some(LOCK.as_bytes())
    );
    assert_eq!(root.read("testdata/demo.partial"), None);
}

#[test]
fn later_runs_only_check_and_download_what_is_missing() {
    let root = Root::new("later");
    root.demo_list(&serve(&[("/files/one", ONE), ("/files/two", TWO)]));
    root.write("bench/testsets/demo.lock", LOCK.as_bytes());
    root.write("testdata/demo/one.jsonl", ONE);
    let out = success(&root.fetch("demo"));
    assert_eq!(
        out,
        "fetched deep/er/two.jsonl\n\
         demo: 2 files in testdata/demo match bench/testsets/demo.lock (1 fetched, 1 present)\n"
    );
    assert_eq!(
        root.read("testdata/demo/deep/er/two.jsonl").as_deref(),
        Some(TWO)
    );

    // Nothing is downloaded when every file is there: the server has nothing to give.
    root.demo_list(&serve(&[]));
    let out = success(&root.fetch("demo"));
    assert_eq!(
        out,
        "demo: 2 files in testdata/demo match bench/testsets/demo.lock (0 fetched, 2 present)\n"
    );
    assert_eq!(
        root.read("bench/testsets/demo.lock").as_deref(),
        Some(LOCK.as_bytes())
    );
}

#[test]
fn a_changed_file_is_reported_and_left_alone() {
    let root = Root::new("changed");
    root.demo_list(&serve(&[("/files/one", ONE), ("/files/two", TWO)]));
    root.write("bench/testsets/demo.lock", LOCK.as_bytes());
    root.write("testdata/demo/one.jsonl", TWO);
    let out = root.fetch("demo");
    // The other file is fetched all the same.
    assert_eq!(text(&out.stdout), "fetched deep/er/two.jsonl\n");
    assert_eq!(
        failure(&out),
        format!(
            "bench fetch: one.jsonl: changed: SHA-256 {TWO_SHA} differs from \
             bench/testsets/demo.lock, left as it is\n\
             bench fetch: demo: 1 of 2 files missing or wrong\n"
        )
    );
    assert_eq!(root.read("testdata/demo/one.jsonl").as_deref(), Some(TWO));
    assert_eq!(
        root.read("testdata/demo/deep/er/two.jsonl").as_deref(),
        Some(TWO)
    );
    assert_eq!(
        root.read("bench/testsets/demo.lock").as_deref(),
        Some(LOCK.as_bytes())
    );
}

#[test]
fn a_download_with_another_checksum_is_not_kept_and_no_lock_file_written() {
    let root = Root::new("differs");
    root.demo_list(&serve(&[("/files/one", TWO), ("/files/two", TWO)]));
    let out = root.fetch("demo");
    assert_eq!(text(&out.stdout), "fetched deep/er/two.jsonl\n");
    assert_eq!(
        failure(&out),
        format!(
            "bench fetch: one.jsonl: download differs: SHA-256 {TWO_SHA} differs from \
             bench/testsets/demo.csv, not kept\n\
             bench fetch: demo: 1 of 2 files missing or wrong\n"
        )
    );
    assert_eq!(root.read("testdata/demo/one.jsonl"), None);
    assert_eq!(root.read("testdata/demo.partial"), None);
    assert_eq!(root.read("bench/testsets/demo.lock"), None);
}

#[test]
fn a_failed_download_is_reported() {
    let root = Root::new("failed");
    root.demo_list(&serve(&[("/files/two", TWO)]));
    let err = failure(&root.fetch("demo"));
    assert!(err.starts_with("curl: (22) "), "{err}");
    assert!(
        err.ends_with(
            "bench fetch: one.jsonl: download failed: curl ended with exit status: 22\n\
             bench fetch: demo: 1 of 2 files missing or wrong\n"
        ),
        "{err}"
    );
    assert_eq!(root.read("testdata/demo.partial"), None);
    assert_eq!(root.read("bench/testsets/demo.lock"), None);
}

#[test]
fn without_curl_nothing_is_downloaded() {
    let root = Root::new("no-curl");
    root.demo_list(&serve(&[("/files/one", ONE), ("/files/two", TWO)]));
    let err = failure(&root.command("demo").env("PATH", &root.0).output().unwrap());
    assert!(
        err.starts_with("bench fetch: one.jsonl: download failed: curl did not start: "),
        "{err}"
    );
    assert!(
        err.ends_with("bench fetch: demo: 2 of 2 files missing or wrong\n"),
        "{err}"
    );
}

#[test]
fn list_and_lock_file_must_agree_before_anything_is_downloaded() {
    let root = Root::new("disagree");
    root.demo_list(&serve(&[("/files/one", ONE), ("/files/two", TWO)]));
    let lock = LOCK.replace("one.jsonl", "three.jsonl");
    root.write("bench/testsets/demo.lock", lock.as_bytes());
    let out = root.fetch("demo");
    assert_eq!(
        failure(&out),
        "bench fetch: one.jsonl: not the same in list and lock file\n\
         bench fetch: three.jsonl: not the same in list and lock file\n\
         bench fetch: bench/testsets/demo.csv and bench/testsets/demo.lock disagree on 2 \
         files; fix the list or delete the lock file to write it again\n"
    );
    assert_eq!(out.stdout, b"");
    assert_eq!(root.read("testdata/demo/deep/er/two.jsonl"), None);
}

#[test]
fn an_unreadable_file_in_place_is_an_error() {
    let root = Root::new("unreadable");
    root.demo_list(&serve(&[("/files/one", ONE), ("/files/two", TWO)]));
    fs::create_dir_all(root.0.join("testdata/demo/one.jsonl")).expect("a directory in the way");
    let err = failure(&root.fetch("demo"));
    assert!(err.starts_with("bench fetch: one.jsonl: "), "{err}");
    assert!(
        err.ends_with("bench fetch: demo: 1 of 2 files missing or wrong\n"),
        "{err}"
    );
}

#[test]
fn bad_lists_lock_files_and_names_are_errors() {
    let root = Root::new("bad");
    let err = failure(&root.fetch("demo"));
    assert!(
        err.starts_with("bench fetch: bench/testsets/demo.csv: "),
        "{err}"
    );

    root.write("bench/testsets/demo.csv", b"path,url\n");
    let err = failure(&root.fetch("demo"));
    assert_eq!(
        err,
        format!("bench fetch: bench/testsets/demo.csv: first line must be '{HEADER}'\n")
    );

    root.demo_list("http://127.0.0.1:9");
    root.write("bench/testsets/demo.lock", b"no lock file\n");
    let err = failure(&root.fetch("demo"));
    assert_eq!(
        err,
        "bench fetch: bench/testsets/demo.lock: line 1: expected '<sha256>  <path>'\n"
    );

    fs::remove_file(root.0.join("bench/testsets/demo.lock")).expect("removed");
    fs::create_dir(root.0.join("bench/testsets/demo.lock")).expect("a directory in the way");
    let err = failure(&root.fetch("demo"));
    assert!(
        err.starts_with("bench fetch: bench/testsets/demo.lock: "),
        "{err}"
    );

    for name in ["", "../demo", "Demo", "demo/x"] {
        let err = failure(&root.fetch(name));
        assert_eq!(
            err,
            format!(
                "bench fetch: test set name '{name}' must be lowercase letters, digits and '-'\n"
            )
        );
    }
}

#[cfg(unix)]
#[test]
fn a_lock_file_that_cannot_be_written_is_an_error() {
    let root = Root::new("unwritable");
    root.list(&[]);
    // A link to a directory that does not exist: it reads as "no lock file", and writing
    // through it fails.
    std::os::unix::fs::symlink("missing/demo.lock", root.0.join("bench/testsets/demo.lock"))
        .expect("a dangling link");
    let err = failure(&root.fetch("demo"));
    assert!(
        err.starts_with("bench fetch: bench/testsets/demo.lock: "),
        "{err}"
    );
}
