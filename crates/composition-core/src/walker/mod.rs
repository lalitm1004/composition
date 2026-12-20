//! Recursive filesystem walking with a builder-style configuration.
//!
//! The entry point is [`WalkOptions`], a builder that configures filtering and
//! then produces a [`Walker`] via [`Walker::new`]. A [`Walker`] can then
//! be consumed in one of two ways:
//!
//! * [`Walker::collect`] — eagerly allocates and returns a `Vec<PathBuf>`.
//! * [`Walker::iter`] — lazily yields a stream of `Result<PathBuf, WalkError>`
//!   (also usable in `for` loops via `IntoIterator`), so callers can plug it
//!   into e.g. rayon with `.par_bridge()`.
//!
//! ```
//! use composition_core::{WalkOptions, Walker, WalkError};
//!
//! # fn main() -> Result<(), WalkError> {
//! let options = WalkOptions::new()
//!     .ignore_dotfolders(true)
//!     .extensions(["rs", "toml"]);
//!
//! // Eagerly collect everything into a Vec.
//! let files: Vec<_> = Walker::new(".", options.clone())?.collect()?;
//!
//! // Or lazily iterate, stopping early if desired.
//! for file in Walker::new(".", options)? {
//!     let path = file?;
//!     println!("{path:?}");
//! }
//! # Ok(())
//! # }
//! ```

mod error;
mod options;

#[cfg(test)]
mod tests;

pub use error::WalkError;
pub use options::WalkOptions;

use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};

use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::{
    WalkBuilder,
    overrides::{Override, OverrideBuilder},
};

/// A configured, lazily-iterable directory walk.
///
/// Obtain one via [`Walker::new`], then consume it
/// with [`Walker::collect`], [`Walker::iter`], or a `for` loop.
#[derive(Debug)]
pub struct Walker {
    root: PathBuf,
    options: WalkOptions,
    overrides: Option<Override>,
    filenames: Option<GlobSet>,
}

impl Walker {
    /// Create a [`Walker`] from an explicit root and configuration.
    ///
    /// Returns an error if `root` does not exist or a blacklist/filename glob
    /// is invalid.
    pub fn new(root: impl AsRef<Path>, options: WalkOptions) -> Result<Self, WalkError> {
        let root = root.as_ref();

        if !root.exists() {
            return Err(WalkError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                format!("path does not exist: {}", root.display()),
            )));
        }

        let overrides = if options.globs_blacklist.is_empty() {
            None
        } else {
            let mut builder = OverrideBuilder::new(root);
            for glob in &options.globs_blacklist {
                builder.add(&format!("!{glob}"))?;
            }
            Some(builder.build()?)
        };

        let filenames = if options.filenames.is_empty() {
            None
        } else {
            let mut builder = GlobSetBuilder::new();
            for glob in &options.filenames {
                builder.add(Glob::new(glob.as_str())?);
            }
            Some(builder.build()?)
        };

        Ok(Self {
            root: root.to_path_buf(),
            options,
            overrides,
            filenames,
        })
    }

    /// Eagerly walk the tree and collect every matching file into a `Vec`.
    ///
    /// Returns the first error encountered (unless [`WalkOptions::skip_errors`]
    /// is enabled, in which case failing entries are skipped).
    pub fn collect(self) -> Result<Vec<PathBuf>, WalkError> {
        self.iter().collect()
    }

    /// Lazily walk the tree, yielding each matching file as it is found.
    ///
    /// Because iteration is lazy, this can be composed with e.g. rayon
    /// (`.par_bridge()`) without materializing the whole list first.
    pub fn iter(self) -> WalkIter {
        let Self {
            root,
            options,
            overrides,
            filenames,
        } = self;

        let mut builder = WalkBuilder::new(&root);
        builder
            .hidden(false)
            .ignore(false)
            .git_global(false)
            .git_exclude(false)
            .parents(false)
            .require_git(false)
            .git_ignore(options.respect_gitignore)
            .follow_links(options.follow_symlinks)
            .filter_entry(build_entry_filter(&options));

        if let Some(overrides) = overrides {
            builder.overrides(overrides);
        }

        WalkIter {
            inner: builder.build(),
            extensions: options.extensions,
            filenames,
            skip_errors: options.skip_errors,
        }
    }
}

impl IntoIterator for Walker {
    type Item = Result<PathBuf, WalkError>;
    type IntoIter = WalkIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The lazy iterator returned by [`Walker::iter`].
///
/// Yields [`Result<PathBuf, WalkError>`] for every matching file.
pub struct WalkIter {
    inner: ignore::Walk,
    extensions: HashSet<String>,
    filenames: Option<GlobSet>,
    skip_errors: bool,
}

impl Iterator for WalkIter {
    type Item = Result<PathBuf, WalkError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.inner.next() {
                None => return None,
                Some(Err(_)) if self.skip_errors => continue,
                Some(Err(err)) => return Some(Err(WalkError::Ignore(err))),
                Some(Ok(entry)) => {
                    if !entry.file_type().is_some_and(|t| t.is_file()) {
                        continue;
                    }
                    if !has_allowed(entry.path(), &self.extensions, self.filenames.as_ref()) {
                        continue;
                    }
                    return Some(Ok(entry.into_path()));
                }
            }
        }
    }
}

/// Builds the `filter_entry` predicate. Returning `false` for a directory
/// prunes its whole subtree.
fn build_entry_filter(
    options: &WalkOptions,
) -> impl Fn(&ignore::DirEntry) -> bool + Send + Sync + 'static {
    let dirs = options.dir_blacklist.clone();
    let files = options.file_blacklist.clone();
    let (no_dot_dirs, no_dot_files) = (options.ignore_dotfolders, options.ignore_dotfiles);

    move |entry| {
        // Never filter the root itself (e.g. "." would match the dotfolder rule).
        if entry.depth() == 0 {
            return true;
        }

        let name = entry.file_name().to_string_lossy();
        let is_dir = entry.file_type().is_some_and(|t| t.is_dir());

        if is_dir {
            !(dirs.contains(name.as_ref()) || (no_dot_dirs && name.starts_with('.')))
        } else {
            !(files.contains(name.as_ref()) || (no_dot_files && name.starts_with('.')))
        }
    }
}

fn has_allowed(path: &Path, extensions: &HashSet<String>, filenames: Option<&GlobSet>) -> bool {
    if extensions.is_empty() && filenames.is_none() {
        return true;
    }

    if path
        .extension()
        .is_some_and(|ext| extensions.contains(&ext.to_string_lossy().to_lowercase()))
    {
        return true;
    }

    filenames.is_some_and(|set| path.file_name().is_some_and(|name| set.is_match(name)))
}
