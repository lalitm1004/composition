//! Builder configuration for [`Walker`](super::Walker).

use std::collections::HashSet;

/// Configuration for [`Walker`].
///
/// All setters consume and return `Self` so they can be chained. The library
/// applies no opinionated defaults: every filter starts disabled and must be
/// opted into explicitly (or via the application's own configuration).
#[derive(Debug, Clone, Default)]
pub struct WalkOptions {
    pub(super) respect_gitignore: bool,
    pub(super) ignore_dotfolders: bool,
    pub(super) ignore_dotfiles: bool,
    pub(super) follow_symlinks: bool,
    pub(super) skip_errors: bool,
    pub(super) dir_blacklist: HashSet<String>,
    pub(super) file_blacklist: HashSet<String>,
    pub(super) globs_blacklist: Vec<String>,
    pub(super) extensions: HashSet<String>,
    pub(super) filenames: Vec<String>,
}

impl WalkOptions {
    /// Create a [`WalkOptions`] with every filter disabled.
    pub fn new() -> Self {
        Self::default()
    }

    /// Honor every `.gitignore` found while descending. Each one applies only
    /// to its own directory and below, with `!negation` support.
    /// `.gitignore` files *above* the root are never consulted.
    pub fn respect_gitignore(mut self, yes: bool) -> Self {
        self.respect_gitignore = yes;
        self
    }

    /// Skip directories whose name starts with `.` (the root itself is never skipped).
    pub fn ignore_dotfolders(mut self, yes: bool) -> Self {
        self.ignore_dotfolders = yes;
        self
    }

    /// Skip files whose name starts with `.`.
    pub fn ignore_dotfiles(mut self, yes: bool) -> Self {
        self.ignore_dotfiles = yes;
        self
    }

    /// Follow symlinks. When off, symlinks are not listed or descended into.
    pub fn follow_symlinks(mut self, yes: bool) -> Self {
        self.follow_symlinks = yes;
        self
    }

    /// Silently skip unreadable entries (permission denied, broken links, ...)
    /// instead of returning the first error.
    pub fn skip_errors(mut self, yes: bool) -> Self {
        self.skip_errors = yes;
        self
    }

    /// Directory *names* to prune entirely (e.g. `"node_modules"`).
    /// Matches at any depth; the whole subtree is never entered.
    pub fn blacklist_dirs<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.dir_blacklist.extend(names.into_iter().map(Into::into));
        self
    }

    /// File *names* to skip (e.g. `"Cargo.lock"`). Matches at any depth.
    pub fn blacklist_files<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.file_blacklist
            .extend(names.into_iter().map(Into::into));
        self
    }

    /// Gitignore-style globs (relative to the root) to exclude, e.g.
    /// `"**/*.min.js"` or `"docs/build"`. Use these for path-specific rules;
    /// the blacklists above match by name only.
    pub fn blacklist_globs<I, S>(mut self, globs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.globs_blacklist
            .extend(globs.into_iter().map(Into::into));
        self
    }

    /// Only return files with one of these extensions (case-insensitive,
    /// leading dot optional). Leave unset to return every file.
    pub fn extensions<I, S>(mut self, exts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.extensions.extend(
            exts.into_iter()
                .map(|e| e.as_ref().trim_start_matches('.').to_lowercase()),
        );
        self
    }

    /// Only return files whose *name* matches one of these gitignore-style
    /// globs (e.g. `"Dockerfile*"`), matched case-sensitively against the file
    /// name. This covers extensionless files like `Makefile` and `Dockerfile`.
    pub fn filenames<I, S>(mut self, globs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.filenames.extend(globs.into_iter().map(Into::into));
        self
    }
}
