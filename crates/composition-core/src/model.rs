//! Core data model: line buckets and analysis results.

use std::path::PathBuf;

/// The semantic bucket a single physical line falls into.
///
/// A line is assigned exactly one bucket:
///
/// * [`LineKind::Code`] - contains at least one code token (a trailing comment
///   does not change this).
/// * [`LineKind::Comment`] - its entire non-whitespace content is a comment.
/// * [`LineKind::Blank`] - it is empty or whitespace-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineKind {
    Code,
    Comment,
    Blank,
}

/// Bucketed line counts.
///
/// The three fields always sum to the total number of physical lines counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LineCounts {
    /// Lines containing code.
    pub code: u64,
    /// Lines that are entirely comments.
    pub comment: u64,
    /// Empty or whitespace-only lines.
    pub blank: u64,
}

impl LineCounts {
    /// The total number of lines across all buckets.
    pub fn total(self) -> u64 {
        self.code + self.comment + self.blank
    }

    /// Record a single classified line.
    pub fn add(&mut self, kind: LineKind) {
        match kind {
            LineKind::Code => self.code += 1,
            LineKind::Comment => self.comment += 1,
            LineKind::Blank => self.blank += 1,
        }
    }
}

impl std::ops::Add for LineCounts {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            code: self.code + rhs.code,
            comment: self.comment + rhs.comment,
            blank: self.blank + rhs.blank,
        }
    }
}

impl std::ops::AddAssign for LineCounts {
    fn add_assign(&mut self, rhs: Self) {
        self.code += rhs.code;
        self.comment += rhs.comment;
        self.blank += rhs.blank;
    }
}

/// Bucketed counts for a single file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStats {
    /// The file that was analyzed.
    pub path: PathBuf,
    /// The resolved language display name, or `None` if no profile matched.
    pub language: Option<String>,
    /// Bucketed line counts for this file.
    pub counts: LineCounts,
}

/// Aggregated bucketed counts for a single language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageStats {
    /// The language's display name.
    pub name: String,
    /// Bucketed line counts summed across every file of this language.
    pub counts: LineCounts,
    /// The number of files attributed to this language.
    pub files: u64,
}

/// The complete result of an analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Per-language results, sorted by total lines descending (then by name).
    pub per_language: Vec<LanguageStats>,
    /// The aggregate across every file, regardless of language.
    pub total: LineCounts,
    /// The number of files analyzed.
    pub total_files: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_start_at_zero() {
        assert_eq!(LineCounts::default().total(), 0);
    }

    #[test]
    fn add_records_each_kind() {
        let mut counts = LineCounts::default();
        counts.add(LineKind::Code);
        counts.add(LineKind::Code);
        counts.add(LineKind::Comment);
        counts.add(LineKind::Blank);

        assert_eq!(counts.code, 2);
        assert_eq!(counts.comment, 1);
        assert_eq!(counts.blank, 1);
        assert_eq!(counts.total(), 4);
    }

    #[test]
    fn add_combines_counts() {
        let a = LineCounts {
            code: 1,
            comment: 2,
            blank: 3,
        };
        let b = LineCounts {
            code: 10,
            comment: 20,
            blank: 30,
        };
        assert_eq!(
            a + b,
            LineCounts {
                code: 11,
                comment: 22,
                blank: 33
            }
        );
    }
}
