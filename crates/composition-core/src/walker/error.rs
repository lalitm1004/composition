//! Error type for filesystem walking.

/// Errors produced while walking the filesystem.
#[derive(Debug, thiserror::Error)]
pub enum WalkError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("ignore: {0}")]
    Ignore(#[from] ignore::Error),

    #[error("glob: {0}")]
    Glob(#[from] globset::Error),
}
