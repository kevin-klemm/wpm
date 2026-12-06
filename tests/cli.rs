//! Tests of the `wpm` binary's non-interactive paths, run against a
//! temporary config directory.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn wpm(config: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wpm"))
        .args(args)
        .env("XDG_CONFIG_HOME", config)
        .env("TZ", "UTC")
        .output()
        .expect("wpm runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn stats_without_bests_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let out = wpm(dir.path(), &["--stats"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("No personal bests yet"));
}

#[test]
fn stats_lists_saved_bests() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("wpm");
    fs::create_dir_all(&store).unwrap();
    fs::write(
        store.join("personal-bests.json"),
        r#"{
            "time 30": {"wpm": 92.4, "rawWpm": 99.1, "accuracy": 97.6, "timestamp": 0},
            "words 10": {"wpm": 101.0, "rawWpm": 104.0, "accuracy": 100.0, "timestamp": 0},
            "broken": {"wpm": "fast"}
        }"#,
    )
    .unwrap();

    let out = wpm(dir.path(), &["--stats"]);
    assert!(out.status.success());
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "a header and two valid bests:\n{text}");
    assert!(lines[0].starts_with("test"));
    assert!(lines[1].starts_with("time 30") && lines[1].contains("92"));
    assert!(lines[2].starts_with("words 10") && lines[2].ends_with("1970-01-01"));
}

#[test]
fn help_and_version_describe_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let help = wpm(dir.path(), &["--help"]);
    assert!(help.status.success());
    assert!(stdout(&help).contains("--stats"));

    let version = wpm(dir.path(), &["--version"]);
    assert!(version.status.success());
    assert!(stdout(&version).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn rejects_invalid_options() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        &["--time", "-w", "10"][..],
        &["--language", "klingon"],
        &["--bogus"],
    ] {
        let out = wpm(dir.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(!out.stderr.is_empty());
    }
}
