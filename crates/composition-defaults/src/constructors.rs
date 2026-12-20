//! Constructors for building [`LanguageProfile`]s and [`CommentSpec`]s.

use composition_core::{BlockComment, CommentSpec, LanguageProfile, StringSpec};

pub(crate) fn profile(
    display: &str,
    extensions: &[&str],
    comments: CommentSpec,
) -> LanguageProfile {
    LanguageProfile {
        display: display.into(),
        extensions: extensions.iter().map(|s| s.to_string()).collect(),
        filenames: Vec::new(),
        shebangs: Vec::new(),
        comments,
    }
}

pub(crate) fn shebang(
    display: &str,
    extensions: &[&str],
    shebangs: &[&str],
    comments: CommentSpec,
) -> LanguageProfile {
    let mut profile = profile(display, extensions, comments);
    profile.shebangs = shebangs.iter().map(|s| s.to_string()).collect();
    profile
}

pub(crate) trait WithFilenames {
    fn with_filenames(self, filenames: &[&str]) -> Self;
}

impl WithFilenames for LanguageProfile {
    fn with_filenames(mut self, filenames: &[&str]) -> Self {
        self.filenames = filenames.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// Build a [`CommentSpec`] from line comments, block comments, strings, and
/// docstring delimiters.
pub(crate) fn spec(
    line: &[&str],
    block: Vec<BlockComment>,
    strings: Vec<StringSpec>,
    doc_strings: &[&str],
) -> CommentSpec {
    CommentSpec {
        line: line.iter().map(|s| s.to_string()).collect(),
        block,
        strings,
        doc_strings: doc_strings.iter().map(|s| s.to_string()).collect(),
    }
}

/// A C-family comment style: `//` line, non-nesting `/* */` block, and
/// double/single-quoted literals.
pub(crate) fn c_style() -> CommentSpec {
    spec(
        &["//"],
        vec![block("/*", "*/", false)],
        vec![dq(), sq()],
        &[],
    )
}

/// A C-family style with *nested* block comments (Rust, Swift, Kotlin, Scala).
pub(crate) fn c_style_nested_with_triple() -> CommentSpec {
    spec(
        &["//"],
        vec![block("/*", "*/", true)],
        vec![dq(), triple("\"\"\"")],
        &[],
    )
}

/// An HTML/XML comment style: `<!-- -->` block only.
pub(crate) fn markup() -> CommentSpec {
    spec(
        &[],
        vec![block("<!--", "-->", false)],
        vec![dq(), sq()],
        &[],
    )
}

pub(crate) fn block(start: &str, end: &str, nestable: bool) -> BlockComment {
    BlockComment {
        start: start.into(),
        end: end.into(),
        nestable,
    }
}

/// A double-quoted string with backslash escapes.
pub(crate) fn dq() -> StringSpec {
    StringSpec {
        start: "\"".into(),
        end: "\"".into(),
        escapes: true,
        multiline: false,
    }
}

/// A single-quoted string with backslash escapes.
pub(crate) fn sq() -> StringSpec {
    StringSpec {
        start: "'".into(),
        end: "'".into(),
        escapes: true,
        multiline: false,
    }
}

/// A backtick template literal with escapes, spanning multiple lines.
pub(crate) fn backtick() -> StringSpec {
    StringSpec {
        start: "`".into(),
        end: "`".into(),
        escapes: true,
        multiline: true,
    }
}

/// A triple-quoted string that spans multiple lines.
pub(crate) fn triple(delim: &str) -> StringSpec {
    StringSpec {
        start: delim.into(),
        end: delim.into(),
        escapes: true,
        multiline: true,
    }
}

/// A raw (non-escaping) string with an explicit end delimiter.
pub(crate) fn raw(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: false,
    }
}

/// A raw (non-escaping) string that may span multiple lines.
pub(crate) fn raw_multiline(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: true,
    }
}

/// A plain (non-escaping) single-line string.
pub(crate) fn plain(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: false,
    }
}
