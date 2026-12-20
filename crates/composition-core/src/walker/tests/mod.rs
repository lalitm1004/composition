//! Deterministic unit tests: per-option behavior and targeted combinations.

mod fixture;
mod proptest;

use std::path::PathBuf;

use fixture::{Node, collect_relative};

use super::{WalkError, WalkOptions, Walker};

#[test]
fn new_errors_on_missing_root() {
    let err = Walker::new("/definitely/does/not/exist", WalkOptions::new()).unwrap_err();
    assert!(matches!(err, WalkError::Io(_)));
}

#[test]
fn invalid_blacklist_glob_errors() {
    let dir = fixture::build(&[Node::File("a.rs", "")]);
    // Blacklist globs are compiled by the `ignore` crate's override builder,
    // so their errors surface as `WalkError::Ignore`.
    let err = Walker::new(dir.path(), WalkOptions::new().blacklist_globs(["["])).unwrap_err();
    assert!(matches!(err, WalkError::Ignore(_)));
}

#[test]
fn invalid_filename_glob_errors() {
    let dir = fixture::build(&[Node::File("a.rs", "")]);
    let err = Walker::new(dir.path(), WalkOptions::new().filenames(["["])).unwrap_err();
    assert!(matches!(err, WalkError::Glob(_)));
}

#[test]
fn collect_returns_files_recursively() {
    let dir = fixture::build(&[
        Node::File("a.rs", ""),
        Node::Dir(
            "src",
            vec![Node::File("b.rs", ""), Node::File("c.toml", "")],
        ),
    ]);

    let got = collect_relative(dir.path(), WalkOptions::new());
    assert_eq!(
        got,
        vec![
            PathBuf::from("a.rs"),
            PathBuf::from("src/b.rs"),
            PathBuf::from("src/c.toml"),
        ]
    );
}

#[test]
fn ignore_dotfolders_true_skips_dot_dirs() {
    let dir = fixture::build(&[
        Node::File("keep.rs", ""),
        Node::Dir(".hidden", vec![Node::File("x.rs", "")]),
    ]);

    let got = collect_relative(dir.path(), WalkOptions::new().ignore_dotfolders(true));
    assert_eq!(got, vec![PathBuf::from("keep.rs")]);
}

#[test]
fn ignore_dotfolders_false_includes_dot_dirs() {
    let dir = fixture::build(&[
        Node::File("keep.rs", ""),
        Node::Dir(".hidden", vec![Node::File("x.rs", "")]),
    ]);

    let got = collect_relative(dir.path(), WalkOptions::new().ignore_dotfolders(false));
    assert_eq!(
        got,
        vec![PathBuf::from(".hidden/x.rs"), PathBuf::from("keep.rs")]
    );
}

#[test]
fn ignore_dotfiles_true_skips_dot_files() {
    let dir = fixture::build(&[
        Node::File("keep.rs", ""),
        Node::File(".env", ""),
        Node::Dir("sub", vec![Node::File(".hidden.rs", "")]),
    ]);

    let got = collect_relative(dir.path(), WalkOptions::new().ignore_dotfiles(true));
    assert_eq!(got, vec![PathBuf::from("keep.rs")]);
}

#[test]
fn ignore_dotfiles_false_includes_dot_files() {
    let dir = fixture::build(&[Node::File("keep.rs", ""), Node::File(".env", "")]);

    let got = collect_relative(dir.path(), WalkOptions::new().ignore_dotfiles(false));
    assert_eq!(got, vec![PathBuf::from(".env"), PathBuf::from("keep.rs")]);
}

#[test]
fn extensions_are_case_insensitive_and_dot_optional() {
    let dir = fixture::build(&[
        Node::File("a.rs", ""),
        Node::File("b.RS", ""),
        Node::File("c.toml", ""),
    ]);

    let got = collect_relative(dir.path(), WalkOptions::new().extensions([".rs"]));
    assert_eq!(got, vec![PathBuf::from("a.rs"), PathBuf::from("b.RS")]);
}

#[test]
fn no_extensions_returns_all_files() {
    let dir = fixture::build(&[
        Node::File("a.rs", ""),
        Node::File("b.toml", ""),
        Node::File("c", ""),
    ]);

    let got = collect_relative(dir.path(), WalkOptions::new());
    assert_eq!(
        got,
        vec![
            PathBuf::from("a.rs"),
            PathBuf::from("b.toml"),
            PathBuf::from("c"),
        ]
    );
}

#[test]
fn filenames_match_extensionless_files() {
    let dir = fixture::build(&[
        Node::File("Makefile", ""),
        Node::File("Dockerfile.dev", ""),
        Node::File("main.rs", ""),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new().filenames(["Makefile", "Dockerfile*"]),
    );
    assert_eq!(
        got,
        vec![PathBuf::from("Dockerfile.dev"), PathBuf::from("Makefile")]
    );
}

#[test]
fn blacklist_dirs_prunes_subtree() {
    let dir = fixture::build(&[
        Node::File("top.rs", ""),
        Node::Dir("node_modules", vec![Node::File("x.rs", "")]),
        Node::Dir(
            "src",
            vec![
                Node::Dir("node_modules", vec![Node::File("y.rs", "")]),
                Node::File("z.rs", ""),
            ],
        ),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new().blacklist_dirs(["node_modules"]),
    );
    assert_eq!(
        got,
        vec![PathBuf::from("src/z.rs"), PathBuf::from("top.rs")]
    );
}

#[test]
fn blacklist_files_matches_any_depth() {
    let dir = fixture::build(&[
        Node::File("Cargo.lock", ""),
        Node::Dir("sub", vec![Node::File("Cargo.lock", "")]),
        Node::File("keep.rs", ""),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new().blacklist_files(["Cargo.lock"]),
    );
    assert_eq!(got, vec![PathBuf::from("keep.rs")]);
}

#[test]
fn blacklist_globs_excludes_matches() {
    let dir = fixture::build(&[
        Node::File("a.rs", ""),
        Node::Dir("docs", vec![Node::File("b.rs", "")]),
        Node::File("min.min.js", ""),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new().blacklist_globs(["docs/**", "*.min.js"]),
    );
    assert_eq!(got, vec![PathBuf::from("a.rs")]);
}

#[test]
fn respect_gitignore_honors_ignore_and_negation() {
    let dir = fixture::build(&[
        Node::File(".gitignore", "*.log\n!keep.log\n"),
        Node::File("a.log", ""),
        Node::File("keep.log", ""),
        Node::File("b.rs", ""),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new()
            .respect_gitignore(true)
            .ignore_dotfiles(false),
    );
    assert_eq!(
        got,
        vec![
            PathBuf::from(".gitignore"),
            PathBuf::from("b.rs"),
            PathBuf::from("keep.log"),
        ]
    );
}

#[test]
fn respect_gitignore_disabled_ignores_gitignore() {
    let dir = fixture::build(&[
        Node::File(".gitignore", "*.log\n"),
        Node::File("a.log", ""),
        Node::File("b.rs", ""),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new()
            .respect_gitignore(false)
            .ignore_dotfiles(false),
    );
    assert_eq!(
        got,
        vec![
            PathBuf::from(".gitignore"),
            PathBuf::from("a.log"),
            PathBuf::from("b.rs"),
        ]
    );
}

#[cfg(unix)]
#[test]
fn follow_symlinks_disabled_skips_links() {
    let dir = fixture::build(&[Node::File("real.rs", "")]);
    fixture::symlink(dir.path(), "link.rs", "real.rs");

    let got = collect_relative(dir.path(), WalkOptions::new().follow_symlinks(false));
    assert_eq!(got, vec![PathBuf::from("real.rs")]);
}

#[cfg(unix)]
#[test]
fn follow_symlinks_enabled_follows_links() {
    let dir = fixture::build(&[Node::File("real.rs", "")]);
    fixture::symlink(dir.path(), "link.rs", "real.rs");

    let got = collect_relative(dir.path(), WalkOptions::new().follow_symlinks(true));
    assert_eq!(
        got,
        vec![PathBuf::from("link.rs"), PathBuf::from("real.rs")]
    );
}

#[cfg(unix)]
#[test]
fn skip_errors_disabled_returns_error() {
    let dir = fixture::build(&[
        Node::File("ok.rs", ""),
        Node::Dir("locked", vec![Node::File("secret.rs", "")]),
    ]);
    fixture::make_unreadable_dir(dir.path(), "locked");
    if fixture::dir_is_readable(&dir.path().join("locked")) {
        return;
    }

    let result = Walker::new(dir.path(), WalkOptions::new().skip_errors(false))
        .unwrap()
        .collect();
    assert!(result.is_err());
}

#[cfg(unix)]
#[test]
fn skip_errors_enabled_skips_unreadable() {
    let dir = fixture::build(&[
        Node::File("ok.rs", ""),
        Node::Dir("locked", vec![Node::File("secret.rs", "")]),
    ]);
    fixture::make_unreadable_dir(dir.path(), "locked");
    if fixture::dir_is_readable(&dir.path().join("locked")) {
        return;
    }

    let got = collect_relative(dir.path(), WalkOptions::new().skip_errors(true));
    assert_eq!(got, vec![PathBuf::from("ok.rs")]);
}

#[test]
fn for_loop_via_into_iterator() {
    let dir = fixture::build(&[Node::File("a.rs", ""), Node::File("b.rs", "")]);

    let mut got: Vec<PathBuf> = Walker::new(dir.path(), WalkOptions::new())
        .unwrap()
        .into_iter()
        .map(|res| res.unwrap().strip_prefix(dir.path()).unwrap().to_path_buf())
        .collect();
    got.sort();

    assert_eq!(got, vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")]);
}

#[test]
fn combo_dotfolders_and_extensions() {
    let dir = fixture::build(&[
        Node::File("a.rs", ""),
        Node::File("b.toml", ""),
        Node::Dir(".git", vec![Node::File("c.rs", "")]),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new()
            .ignore_dotfolders(true)
            .extensions(["rs"]),
    );
    assert_eq!(got, vec![PathBuf::from("a.rs")]);
}

#[test]
fn combo_gitignore_extensions_dotfiles() {
    let dir = fixture::build(&[
        Node::File(".gitignore", "*.log\n"),
        Node::File("a.log", ""),
        Node::File("b.rs", ""),
        Node::File(".hidden.rs", ""),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new()
            .respect_gitignore(true)
            .ignore_dotfiles(true)
            .extensions(["rs"]),
    );
    assert_eq!(got, vec![PathBuf::from("b.rs")]);
}

#[test]
fn combo_blacklist_dirs_and_globs() {
    let dir = fixture::build(&[
        Node::File("top.rs", ""),
        Node::Dir("vendor", vec![Node::File("v.rs", "")]),
        Node::Dir("docs", vec![Node::File("d.rs", "")]),
    ]);

    let got = collect_relative(
        dir.path(),
        WalkOptions::new()
            .blacklist_dirs(["vendor"])
            .blacklist_globs(["docs/**"]),
    );
    assert_eq!(got, vec![PathBuf::from("top.rs")]);
}

#[cfg(unix)]
#[test]
fn combo_skip_errors_and_follow_symlinks() {
    let dir = fixture::build(&[
        Node::File("real.rs", ""),
        Node::Dir("locked", vec![Node::File("secret.rs", "")]),
    ]);
    fixture::symlink(dir.path(), "link.rs", "real.rs");
    fixture::make_unreadable_dir(dir.path(), "locked");
    if fixture::dir_is_readable(&dir.path().join("locked")) {
        return;
    }

    let got = collect_relative(
        dir.path(),
        WalkOptions::new().follow_symlinks(true).skip_errors(true),
    );
    assert_eq!(
        got,
        vec![PathBuf::from("link.rs"), PathBuf::from("real.rs")]
    );
}
