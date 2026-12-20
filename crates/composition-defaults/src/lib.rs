//! Curated, opinionated language definitions for [`composition_core`].
//!
//! This crate ships the built-in catalog of [`LanguageProfile`]s (extensions,
//! filenames, shebangs, and comment specs) consumed by the `composition` CLI
//! when no user configuration overrides them. It is deliberately separate from
//! [`composition_core`], which stays opinion-free and ships no defaults.
//!
//! The comment specs here aim to be accurate: block-comment nesting, string and
//! character literals, raw strings, and docstrings are captured per language so
//! the classifier does not miscount comment markers inside strings.

use composition_core::{BlockComment, CommentSpec, LanguageProfile, StringSpec};

/// The built-in catalog of language definitions.
///
/// Every entry is validated for ambiguity (duplicate extensions, filenames, or
/// shebangs) when compiled into a [`LanguageProfiles`](composition_core::LanguageProfiles).
pub fn languages() -> Vec<LanguageProfile> {
    vec![
        rust(),
        python(),
        javascript(),
        typescript(),
        c(),
        cpp(),
        csharp(),
        java(),
        go(),
        swift(),
        kotlin(),
        scala(),
        dart(),
        ruby(),
        perl(),
        php(),
        lua(),
        haskell(),
        ocaml(),
        julia(),
        elixir(),
        erlang(),
        clojure(),
        r(),
        sql(),
        html(),
        xml(),
        css(),
        sass(),
        markdown(),
        yaml(),
        toml(),
        json(),
        json5(),
        ini(),
        shell(),
        fish(),
        powershell(),
        makefile(),
        dockerfile(),
    ]
}

fn rust() -> LanguageProfile {
    profile(
        "Rust",
        &["rs"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", true)],
            strings: vec![dq(), sq(), raw("r#\"", "\"#")],
            doc_strings: vec![],
        },
    )
}

fn python() -> LanguageProfile {
    shebang(
        "Python",
        &["py", "pyi"],
        &[
            "/usr/bin/env python",
            "/usr/bin/python",
            "/usr/local/bin/python",
            "/bin/python",
        ],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), sq()],
            doc_strings: vec!["\"\"\"".into(), "'''".into()],
        },
    )
}

fn javascript() -> LanguageProfile {
    shebang(
        "JavaScript",
        &["js", "jsx", "mjs", "cjs"],
        &["/usr/bin/env node", "/usr/bin/node"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq(), backtick()],
            doc_strings: vec![],
        },
    )
}

fn typescript() -> LanguageProfile {
    profile(
        "TypeScript",
        &["ts", "tsx"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq(), backtick()],
            doc_strings: vec![],
        },
    )
}

fn c() -> LanguageProfile {
    profile("C", &["c", "h"], c_style_comments())
}

fn cpp() -> LanguageProfile {
    profile(
        "C++",
        &["cpp", "cc", "cxx", "hpp", "hh", "hxx"],
        c_style_comments(),
    )
}

fn csharp() -> LanguageProfile {
    profile(
        "C#",
        &["cs"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![
                dq(),
                sq(),
                StringSpec {
                    start: "$\"".into(),
                    end: "\"".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "@\"".into(),
                    end: "\"".into(),
                    escapes: false,
                    multiline: true,
                },
            ],
            doc_strings: vec![],
        },
    )
}

fn java() -> LanguageProfile {
    profile(
        "Java",
        &["java"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq(), triple("\"\"\"")],
            doc_strings: vec![],
        },
    )
}

fn go() -> LanguageProfile {
    profile(
        "Go",
        &["go"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq(), backtick()],
            doc_strings: vec![],
        },
    )
}

fn swift() -> LanguageProfile {
    profile(
        "Swift",
        &["swift"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", true)],
            strings: vec![dq(), triple("\"\"\"")],
            doc_strings: vec![],
        },
    )
}

fn kotlin() -> LanguageProfile {
    profile(
        "Kotlin",
        &["kt", "kts"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", true)],
            strings: vec![dq(), triple("\"\"\"")],
            doc_strings: vec![],
        },
    )
}

fn scala() -> LanguageProfile {
    profile(
        "Scala",
        &["scala", "sc"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", true)],
            strings: vec![dq(), triple("\"\"\"")],
            doc_strings: vec![],
        },
    )
}

fn dart() -> LanguageProfile {
    profile(
        "Dart",
        &["dart"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", true)],
            strings: vec![dq(), sq(), triple("\"\"\""), triple("'''")],
            doc_strings: vec![],
        },
    )
}

fn ruby() -> LanguageProfile {
    shebang(
        "Ruby",
        &["rb", "erb", "gemspec"],
        &["/usr/bin/env ruby", "/usr/bin/ruby"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![block("=begin", "=end", false)],
            strings: vec![dq(), sq(), backtick()],
            doc_strings: vec![],
        },
    )
}

fn perl() -> LanguageProfile {
    shebang(
        "Perl",
        &["pl", "pm"],
        &["/usr/bin/env perl", "/usr/bin/perl"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn php() -> LanguageProfile {
    profile(
        "PHP",
        &["php", "phtml"],
        CommentSpec {
            line: vec!["//".into(), "#".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn lua() -> LanguageProfile {
    profile(
        "Lua",
        &["lua"],
        CommentSpec {
            line: vec!["--".into()],
            block: vec![block("--[[", "]]", false)],
            strings: vec![
                dq(),
                sq(),
                StringSpec {
                    start: "[[".into(),
                    end: "]]".into(),
                    escapes: false,
                    multiline: true,
                },
            ],
            doc_strings: vec![],
        },
    )
}

fn haskell() -> LanguageProfile {
    profile(
        "Haskell",
        &["hs", "lhs"],
        CommentSpec {
            line: vec!["--".into()],
            block: vec![block("{-", "-}", true)],
            strings: vec![dq()],
            doc_strings: vec![],
        },
    )
}

fn ocaml() -> LanguageProfile {
    profile(
        "OCaml",
        &["ml", "mli"],
        CommentSpec {
            line: vec![],
            block: vec![block("(*", "*)", true)],
            strings: vec![dq()],
            doc_strings: vec![],
        },
    )
}

fn julia() -> LanguageProfile {
    profile(
        "Julia",
        &["jl"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![block("#=", "=#", true)],
            strings: vec![dq(), triple("\"\"\"")],
            doc_strings: vec![],
        },
    )
}

fn elixir() -> LanguageProfile {
    profile(
        "Elixir",
        &["ex", "exs"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), triple("\"\"\"")],
            doc_strings: vec![],
        },
    )
}

fn erlang() -> LanguageProfile {
    profile(
        "Erlang",
        &["erl", "hrl"],
        CommentSpec {
            line: vec!["%".into()],
            block: vec![],
            strings: vec![dq()],
            doc_strings: vec![],
        },
    )
}

fn clojure() -> LanguageProfile {
    profile(
        "Clojure",
        &["clj", "cljs", "cljc", "edn"],
        CommentSpec {
            line: vec![";".into()],
            block: vec![],
            strings: vec![dq()],
            doc_strings: vec![],
        },
    )
}

fn r() -> LanguageProfile {
    profile(
        "R",
        &["r"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn sql() -> LanguageProfile {
    profile(
        "SQL",
        &["sql"],
        CommentSpec {
            line: vec!["--".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![sq(), dq()],
            doc_strings: vec![],
        },
    )
}

fn html() -> LanguageProfile {
    profile("HTML", &["html", "htm"], markup_comments())
}

fn xml() -> LanguageProfile {
    profile("XML", &["xml"], markup_comments())
}

fn css() -> LanguageProfile {
    profile(
        "CSS",
        &["css"],
        CommentSpec {
            line: vec![],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn sass() -> LanguageProfile {
    profile(
        "Sass",
        &["scss", "sass", "less"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn markdown() -> LanguageProfile {
    profile(
        "Markdown",
        &["md", "markdown"],
        CommentSpec {
            line: vec![],
            block: vec![block("<!--", "-->", false)],
            strings: vec![],
            doc_strings: vec![],
        },
    )
}

fn yaml() -> LanguageProfile {
    profile(
        "YAML",
        &["yml", "yaml"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn toml() -> LanguageProfile {
    profile(
        "TOML",
        &["toml"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), sq(), triple("\"\"\""), triple("'''")],
            doc_strings: vec![],
        },
    )
}

fn json() -> LanguageProfile {
    profile(
        "JSON",
        &["json"],
        CommentSpec {
            line: vec![],
            block: vec![],
            strings: vec![dq()],
            doc_strings: vec![],
        },
    )
}

fn json5() -> LanguageProfile {
    profile(
        "JSON5",
        &["json5"],
        CommentSpec {
            line: vec!["//".into()],
            block: vec![block("/*", "*/", false)],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn ini() -> LanguageProfile {
    profile(
        "INI",
        &["ini", "cfg", "conf"],
        CommentSpec {
            line: vec!["#".into(), ";".into()],
            block: vec![],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn shell() -> LanguageProfile {
    shebang(
        "Shell",
        &["sh", "bash", "zsh"],
        &[
            "/bin/sh",
            "/bin/bash",
            "/bin/zsh",
            "/usr/bin/env bash",
            "/usr/bin/env sh",
            "/usr/bin/env zsh",
        ],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), plain("'", "'")],
            doc_strings: vec![],
        },
    )
    .with_filenames(&[
        ".bashrc",
        ".bash_profile",
        ".zshrc",
        ".zprofile",
        ".profile",
    ])
}

fn fish() -> LanguageProfile {
    shebang(
        "Fish",
        &["fish"],
        &["/usr/bin/env fish", "/bin/fish"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![dq(), plain("'", "'")],
            doc_strings: vec![],
        },
    )
}

fn powershell() -> LanguageProfile {
    profile(
        "PowerShell",
        &["ps1", "psm1"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![block("<#", "#>", false)],
            strings: vec![dq(), sq()],
            doc_strings: vec![],
        },
    )
}

fn makefile() -> LanguageProfile {
    profile(
        "Makefile",
        &["mk", "make"],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![],
            doc_strings: vec![],
        },
    )
    .with_filenames(&["Makefile", "makefile", "GNUmakefile"])
}

fn dockerfile() -> LanguageProfile {
    profile(
        "Dockerfile",
        &[],
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![],
            doc_strings: vec![],
        },
    )
    .with_filenames(&["Dockerfile*", "Containerfile"])
}

// --- constructors ---------------------------------------------------------

fn profile(display: &str, extensions: &[&str], comments: CommentSpec) -> LanguageProfile {
    LanguageProfile {
        display: display.into(),
        extensions: extensions.iter().map(|s| s.to_string()).collect(),
        filenames: Vec::new(),
        shebangs: Vec::new(),
        comments,
    }
}

fn shebang(
    display: &str,
    extensions: &[&str],
    shebangs: &[&str],
    comments: CommentSpec,
) -> LanguageProfile {
    let mut profile = profile(display, extensions, comments);
    profile.shebangs = shebangs.iter().map(|s| s.to_string()).collect();
    profile
}

trait WithFilenames {
    fn with_filenames(self, filenames: &[&str]) -> Self;
}

impl WithFilenames for LanguageProfile {
    fn with_filenames(mut self, filenames: &[&str]) -> Self {
        self.filenames = filenames.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// A C-family comment style: `//` line, non-nesting `/* */` block, and
/// double/single-quoted literals.
fn c_style_comments() -> CommentSpec {
    CommentSpec {
        line: vec!["//".into()],
        block: vec![block("/*", "*/", false)],
        strings: vec![dq(), sq()],
        doc_strings: vec![],
    }
}

/// An HTML/XML comment style: `<!-- -->` block only.
fn markup_comments() -> CommentSpec {
    CommentSpec {
        line: vec![],
        block: vec![block("<!--", "-->", false)],
        strings: vec![dq(), sq()],
        doc_strings: vec![],
    }
}

fn block(start: &str, end: &str, nestable: bool) -> BlockComment {
    BlockComment {
        start: start.into(),
        end: end.into(),
        nestable,
    }
}

/// A double-quoted string with backslash escapes.
fn dq() -> StringSpec {
    StringSpec {
        start: "\"".into(),
        end: "\"".into(),
        escapes: true,
        multiline: false,
    }
}

/// A single-quoted string with backslash escapes.
fn sq() -> StringSpec {
    StringSpec {
        start: "'".into(),
        end: "'".into(),
        escapes: true,
        multiline: false,
    }
}

/// A backtick template literal with escapes, spanning multiple lines.
fn backtick() -> StringSpec {
    StringSpec {
        start: "`".into(),
        end: "`".into(),
        escapes: true,
        multiline: true,
    }
}

/// A triple-quoted string that spans multiple lines.
fn triple(delim: &str) -> StringSpec {
    StringSpec {
        start: delim.into(),
        end: delim.into(),
        escapes: true,
        multiline: true,
    }
}

/// A raw (non-escaping) string with an explicit end delimiter.
fn raw(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: false,
    }
}

/// A plain (non-escaping) single-line string.
fn plain(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::LanguageProfiles;

    #[test]
    fn catalog_is_non_empty() {
        assert!(!languages().is_empty());
    }

    #[test]
    fn catalog_compiles_without_ambiguity() {
        // Duplicate extensions, filenames, or shebangs would fail validation.
        let profiles = LanguageProfiles::new(languages()).unwrap();
        assert_eq!(profiles.len(), languages().len());
    }

    #[test]
    fn every_profile_has_a_display_and_matches() {
        for profile in languages() {
            assert!(!profile.display.is_empty());
            assert!(
                !profile.extensions.is_empty()
                    || !profile.filenames.is_empty()
                    || !profile.shebangs.is_empty()
            );
        }
    }

    #[test]
    fn rust_spec_is_accurate() {
        let profiles = LanguageProfiles::new(languages()).unwrap();
        let rust = profiles.get("rs").unwrap();
        assert_eq!(rust.display(), "Rust");
        // Nested block comment: `/* /* */ */` is one comment line.
        let spec = rust.comment();
        let counts = spec.classify(b"/* /* */ */\n");
        assert_eq!(counts.comment, 1);
        assert_eq!(counts.code, 0);
    }

    #[test]
    fn rust_doc_comments_are_comments() {
        let profiles = LanguageProfiles::new(languages()).unwrap();
        let spec = profiles.get("rs").unwrap().comment();

        // `//` is a prefix of `///` and `//!`, and `/*` is a prefix of `/**`
        // and `/*!`, so all four doc-comment forms are classified as comments.
        let counts =
            spec.classify(b"/// outer doc\n//! inner doc\n/** block doc */\n/*! inner block */\n");
        assert_eq!(counts.comment, 4);
        assert_eq!(counts.code, 0);
    }

    #[test]
    fn dockerfile_matches_by_filename() {
        let profiles = LanguageProfiles::new(languages()).unwrap();
        let docker = profiles
            .resolve(std::path::Path::new("Dockerfile.dev"))
            .unwrap();
        assert_eq!(docker.display(), "Dockerfile");
    }
}
