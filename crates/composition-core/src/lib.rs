//! composition-core: an opinion-free engine for analyzing the language
//! composition of a codebase.
//!
//! The crate walks a directory tree, classifies every physical line into one
//! of three buckets ([`LineKind::Code`], [`LineKind::Comment`], or
//! [`LineKind::Blank`]), and aggregates the results per language.
//!
//! The core is deliberately opinion-free: it ships no defaults, no built-in
//! language catalog, and no configuration loading. Every filter, language
//! profile, and comment spec is supplied by the caller. The
//! `composition-defaults` crate ships a curated catalog of language
//! definitions, and the `composition-cli` crate owns configuration and the
//! catalog overlay.
//!
//! # Bucket semantics
//!
//! Each physical line falls into exactly one bucket:
//!
//! * **Code** - contains at least one code token. A trailing comment does not
//!   change this (for example `let x = 1; // note` is code).
//! * **Comment** - the entire non-whitespace content is a comment.
//! * **Blank** - empty or whitespace-only.

mod analyze;
mod classify;
mod model;
mod profile;
mod registry;
mod utils;
mod walker;

pub use analyze::{AnalyzeError, analyze};
pub use classify::{CompileError, CompiledCommentSpec};
pub use model::{FileStats, LanguageStats, LineCounts, LineKind, Report};
pub use profile::{BlockComment, CommentSpec, LanguageProfile, StringSpec};
pub use registry::{CompiledProfile, LanguageProfiles, ProfileError};
pub use walker::{WalkError, WalkOptions, Walker};
