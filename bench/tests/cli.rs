//! Runs the built `bench` binary the way a user does.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::process::{Command, Output};

const SUBCOMMANDS: [&str; 6] = ["fetch", "inventory", "analyze", "run", "report", "proto"];
/// The subcommands that are only a scaffold so far; `inventory` and `proto` have their own
/// tests.
const NOT_IMPLEMENTED: [&str; 4] = ["fetch", "analyze", "run", "report"];

fn bench(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(args)
        .output()
        .expect("the bench binary starts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("output is UTF-8")
}

/// The subcommand names listed under "Commands:" in the help text, without `help`.
fn listed_commands(help: &str) -> Vec<String> {
    help.lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| *name != "help")
        .map(str::to_owned)
        .collect()
}

#[test]
fn help_lists_the_six_subcommands() {
    let out = bench(&["--help"]);
    assert!(out.status.success());
    assert_eq!(listed_commands(&text(&out.stdout)), SUBCOMMANDS);
}

#[test]
fn every_subcommand_has_help() {
    for name in SUBCOMMANDS {
        let out = bench(&[name, "--help"]);
        assert!(out.status.success(), "{name} --help");
        assert!(
            text(&out.stdout).contains(&format!("Usage: bench {name}")),
            "{name} --help"
        );
    }
}

#[test]
fn every_subcommand_fails_until_it_is_implemented() {
    for name in NOT_IMPLEMENTED {
        let out = bench(&[name]);
        assert_eq!(out.status.code(), Some(1), "{name}");
        assert_eq!(
            text(&out.stderr),
            format!("bench {name}: not implemented yet\n")
        );
        assert!(out.stdout.is_empty(), "{name}");
    }
}

#[test]
fn no_arguments_prints_help_and_fails() {
    let out = bench(&[]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(listed_commands(&text(&out.stderr)), SUBCOMMANDS);
}

#[test]
fn unknown_subcommand_is_an_error() {
    let out = bench(&["pack"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("unrecognized subcommand 'pack'"));
}
