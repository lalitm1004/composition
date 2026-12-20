//! Shared helpers used across `composition-core`.

/// Normalize a file extension: trim surrounding whitespace, strip a leading
/// dot, and lowercase.
pub(crate) fn normalize_extension(extension: &str) -> String {
    extension.trim().trim_start_matches('.').to_lowercase()
}
