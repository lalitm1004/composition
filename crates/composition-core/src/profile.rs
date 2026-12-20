//! Language profiles: the data that maps files to languages and comment styles.
//!
//! These types are pure data: they carry no compiled state and no defaults.
//! A caller supplies a [`Vec<LanguageProfile>`] and the core compiles it into
//! a registry for file resolution and line classification.

use serde::{Deserialize, Serialize};

/// A single language profile as written in configuration.
///
/// This is intentionally pure data: it can be deserialized directly from TOML
/// and carries no compiled state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageProfile {
    /// Unique, human-readable label (for example `"Rust"`).
    pub display: String,
    /// File extensions claimed by this language (case-insensitive, leading dot
    /// optional), for example `["rs"]`.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// Filename glob patterns claimed by this language, matched against the
    /// file name (for example `["Dockerfile*", "Makefile"]`).
    #[serde(default)]
    pub filenames: Vec<String>,
    /// Shebang patterns claimed by this language, matched against the first
    /// line of an extensionless file (for example `["#!/usr/bin/env python"]`).
    #[serde(default)]
    pub shebangs: Vec<String>,
    /// The comment style used to bucket lines of this language.
    #[serde(default)]
    pub comments: CommentSpec,
}

/// The comment style of a single language.
///
/// This is pure data supplied by the caller; the core compiles it into a
/// matcher and ships no default specs.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CommentSpec {
    /// Line-comment introducers, for example `["//", "#"]`.
    #[serde(default)]
    pub line: Vec<String>,
    /// Block comments, for example `/* ... */`.
    #[serde(default)]
    pub block: Vec<BlockComment>,
    /// String and character literals the classifier must skip, so comment
    /// markers inside them are not treated as comments.
    #[serde(default)]
    pub strings: Vec<StringSpec>,
    /// Triple-quoted-style docstring delimiters that should be classified as
    /// comments rather than strings (for example Python's `"""` and `'''`).
    #[serde(default)]
    pub doc_strings: Vec<String>,
}

/// A block comment, for example `/* ... */`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockComment {
    /// The opening delimiter.
    pub start: String,
    /// The closing delimiter.
    pub end: String,
    /// Whether block comments nest (for example Rust's `/* /* */ */`).
    #[serde(default)]
    pub nestable: bool,
}

/// A string or character literal the classifier must skip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StringSpec {
    /// The opening delimiter.
    pub start: String,
    /// The closing delimiter.
    pub end: String,
    /// Whether backslash escapes are honored inside this string.
    #[serde(default)]
    pub escapes: bool,
    /// Whether the string may span multiple lines.
    #[serde(default)]
    pub multiline: bool,
}
