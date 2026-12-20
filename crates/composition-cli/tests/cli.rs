//! End-to-end tests that exercise the compiled `composition` binary.

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;

/// Run `composition` with the given arguments, returning its stdout.
fn run_stdout(args: &[&std::path::Path]) -> String {
    let mut cmd = Command::cargo_bin("composition").expect("binary exists");
    for arg in args {
        cmd.arg(arg);
    }
    let output = cmd.output().expect("command runs");
    assert!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout is utf-8")
}

/// The table portion of stdout (everything after the leading `Parsed ...` line),
/// which is deterministic whereas the elapsed time is not.
fn table_of(stdout: &str) -> String {
    stdout
        .lines()
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn analyzes_a_tree_and_prints_a_table() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("main.rs"), "fn main() {}\n// comment\n").unwrap();
    fs::write(dir.path().join("app.py"), "print('hi')\n# comment\n").unwrap();

    let stdout = run_stdout(&[dir.path()]);
    assert!(stdout.starts_with("Parsed 2 files in "));

    insta::assert_snapshot!("analyzes_a_tree", table_of(&stdout));
}

#[test]
fn empty_tree_prints_no_match_message() {
    let dir = tempfile::tempdir().unwrap();
    let stdout = run_stdout(&[dir.path()]);
    assert!(stdout.contains("No files matched any language profile."));
}

#[test]
fn dump_default_config_writes_reloadable_file() {
    let dir = tempfile::tempdir().unwrap();
    let stdout = run_stdout(&[std::path::Path::new("dump-default-config"), dir.path()]);

    let path = dir.path().join("config.toml");
    assert!(path.exists());
    assert!(stdout.contains("Wrote"));
    // The dumped file parses and carries the full built-in catalog.
    let content = fs::read_to_string(&path).unwrap();
    let value: toml::Value = toml::from_str(&content).unwrap();
    assert_eq!(
        value["tracked"].as_array().unwrap().len(),
        composition_defaults::languages().len()
    );
}

#[test]
fn custom_config_replaces_builtin_catalog() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("notes.foo"), "# a comment\n").unwrap();
    fs::write(dir.path().join("main.rs"), "fn main() {}\n").unwrap();

    let config = dir.path().join("config.toml");
    fs::write(
        &config,
        "respect_gitignore = false\n\
         \n\
         [[tracked]]\n\
         display = \"Foo\"\n\
         extensions = [\"foo\"]\n\
         \n\
         [tracked.comments]\n\
         line = [\"#\"]\n",
    )
    .unwrap();

    let stdout = run_stdout(&[std::path::Path::new("--config"), &config, dir.path()]);
    // Only the `.foo` language is tracked, so Rust is not reported.
    assert!(stdout.contains("Foo"));
    assert!(!stdout.contains("Rust"));
}

#[test]
fn flag_overrides_config() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".gitignore"), "secret.rs\n").unwrap();
    fs::write(dir.path().join("secret.rs"), "fn secret() {}\n").unwrap();
    fs::write(dir.path().join("keep.rs"), "fn keep() {}\n").unwrap();

    let config = dir.path().join("config.toml");
    fs::write(
        &config,
        "respect_gitignore = false\n\
         \n\
         [[tracked]]\n\
         display = \"Rust\"\n\
         extensions = [\"rs\"]\n\
         \n\
         [tracked.comments]\n\
         line = [\"//\"]\n",
    )
    .unwrap();

    // Without the flag, the config's `respect_gitignore = false` wins, so both
    // files are counted.
    let stdout = run_stdout(&[std::path::Path::new("--config"), &config, dir.path()]);
    assert!(stdout.starts_with("Parsed 2 files in "));

    // The bare flag overrides the config to true, so `secret.rs` is ignored.
    // The flag comes last so clap doesn't consume the path as its value.
    let stdout = run_stdout(&[
        std::path::Path::new("--config"),
        &config,
        dir.path(),
        std::path::Path::new("--respect-gitignore"),
    ]);
    assert!(stdout.starts_with("Parsed 1 files in "));
}

#[test]
fn missing_path_fails_with_error() {
    let mut cmd = Command::cargo_bin("composition").unwrap();
    cmd.arg("/definitely/does/not/exist");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}
