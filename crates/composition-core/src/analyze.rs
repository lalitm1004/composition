//! End-to-end analysis pipeline: walk, resolve, classify, aggregate.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::model::{LanguageStats, LineCounts, Report};
use crate::registry::{CompiledProfile, LanguageProfiles};
use crate::walker::{WalkError, WalkOptions, Walker};

/// Errors produced by [`analyze`].
#[derive(Debug, thiserror::Error)]
pub enum AnalyzeError {
    #[error("failed to walk directory: {0}")]
    Walk(#[from] WalkError),

    #[error("failed to build thread pool: {0}")]
    ThreadPool(#[from] rayon::ThreadPoolBuildError),
}

/// Analyze the codebase at `root` and return a bucketed [`Report`].
///
/// Files are discovered with `walk`, then resolved to a language profile by
/// extension, filename pattern, and finally shebang. Each matched file is read
/// and classified into code, comment, and blank buckets. Files that match no
/// profile are ignored, and files that cannot be read or are unreadable while
/// walking are silently skipped.
///
/// The walker's extension/filename allow-list is derived from `profiles`, so
/// `walk` should configure discovery behavior (`.gitignore` handling, dotfile
/// filtering, symlinks, blacklists) rather than the allow-list. When any
/// profile declares a shebang, the allow-list is skipped so extensionless
/// scripts are still discovered.
///
/// `threads` controls the size of a dedicated rayon pool for classification;
/// `None` uses rayon's global pool.
pub fn analyze(
    root: impl AsRef<Path>,
    profiles: &LanguageProfiles,
    walk: WalkOptions,
    threads: Option<usize>,
) -> Result<Report, AnalyzeError> {
    let options = if profiles.shebangs().next().is_none() {
        walk.extensions(profiles.extensions())
            .filenames(profiles.filenames())
    } else {
        walk
    };

    // `WalkIter` streams files lazily, so classification overlaps discovery
    // via rayon's `par_bridge` rather than materializing the full list first.
    let walker = Walker::new(root.as_ref(), options)?;
    let aggregated = count(walker.iter(), profiles, threads)?;
    Ok(build_report(aggregated))
}

/// Resolve a file to its profile by extension, filename, then shebang.
fn resolve<'a>(profiles: &'a LanguageProfiles, path: &Path) -> Option<&'a CompiledProfile> {
    profiles.resolve(path).or_else(|| {
        let first_line = read_first_line(path)?;
        profiles.resolve_shebang(&first_line)
    })
}

/// Read the first line of a file, bounded to 512 bytes.
fn read_first_line(path: &Path) -> Option<Vec<u8>> {
    use std::io::Read;

    let mut file = std::fs::File::open(path).ok()?;
    let mut buffer = [0u8; 512];
    let read = file.read(&mut buffer).ok()?;
    if read == 0 {
        return None;
    }

    let mut line = buffer[..read].to_vec();
    if let Some(newline) = line.iter().position(|&byte| byte == b'\n') {
        line.truncate(newline);
    }
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    Some(line)
}

/// Classify one file into its language bucket counts, or `None` if it cannot
/// be resolved to a profile or read.
fn classify_file(profiles: &LanguageProfiles, path: &Path) -> Option<(String, LineCounts)> {
    let profile = resolve(profiles, path)?;
    let bytes = std::fs::read(path).ok()?;
    let counts = profile.comment().classify(&bytes);
    Some((profile.display().to_string(), counts))
}

/// Classify every file in parallel and aggregate per language.
fn count(
    files: impl Iterator<Item = Result<PathBuf, WalkError>> + Send,
    profiles: &LanguageProfiles,
    threads: Option<usize>,
) -> Result<HashMap<String, (LineCounts, u64)>, AnalyzeError> {
    let result = match threads {
        Some(n) => {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(n.max(1))
                .build()?;
            pool.install(|| run_classify(files, profiles))
        }
        None => run_classify(files, profiles),
    };
    Ok(result)
}

/// Stream `files` through rayon, resolving and classifying each in parallel.
fn run_classify(
    files: impl Iterator<Item = Result<PathBuf, WalkError>> + Send,
    profiles: &LanguageProfiles,
) -> HashMap<String, (LineCounts, u64)> {
    files
        .par_bridge()
        .filter_map(|result| {
            let path = result.ok()?;
            classify_file(profiles, &path)
        })
        .fold(HashMap::new, |mut acc, (name, counts)| {
            let entry = acc
                .entry(name)
                .or_insert_with(|| (LineCounts::default(), 0));
            entry.0 += counts;
            entry.1 += 1;
            acc
        })
        .reduce(HashMap::new, |mut acc, other| {
            for (name, (counts, files)) in other {
                let entry = acc
                    .entry(name)
                    .or_insert_with(|| (LineCounts::default(), 0));
                entry.0 += counts;
                entry.1 += files;
            }
            acc
        })
}

/// Sort aggregated results and produce the final [`Report`].
fn build_report(aggregated: HashMap<String, (LineCounts, u64)>) -> Report {
    let mut per_language: Vec<LanguageStats> = aggregated
        .into_iter()
        .map(|(name, (counts, files))| LanguageStats {
            name,
            counts,
            files,
        })
        .collect();

    per_language.sort_by(|a, b| {
        b.counts
            .total()
            .cmp(&a.counts.total())
            .then_with(|| a.name.cmp(&b.name))
    });

    let total = per_language
        .iter()
        .fold(LineCounts::default(), |acc, stats| acc + stats.counts);
    let total_files = per_language.iter().map(|stats| stats.files).sum();

    Report {
        per_language,
        total,
        total_files,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{BlockComment, CommentSpec, LanguageProfile, StringSpec};
    use std::fs;

    fn empty() -> LanguageProfile {
        LanguageProfile {
            display: String::new(),
            extensions: Vec::new(),
            filenames: Vec::new(),
            shebangs: Vec::new(),
            comments: CommentSpec::default(),
        }
    }

    fn rust() -> LanguageProfile {
        LanguageProfile {
            display: "Rust".to_string(),
            extensions: vec!["rs".to_string()],
            comments: CommentSpec {
                line: vec!["//".to_string()],
                block: vec![BlockComment {
                    start: "/*".to_string(),
                    end: "*/".to_string(),
                    nestable: true,
                }],
                strings: vec![StringSpec {
                    start: "\"".to_string(),
                    end: "\"".to_string(),
                    escapes: true,
                    multiline: false,
                }],
                ..CommentSpec::default()
            },
            ..empty()
        }
    }

    fn python() -> LanguageProfile {
        LanguageProfile {
            display: "Python".to_string(),
            extensions: vec!["py".to_string()],
            shebangs: vec!["/usr/bin/env python".to_string()],
            comments: CommentSpec {
                line: vec!["#".to_string()],
                ..CommentSpec::default()
            },
            ..empty()
        }
    }

    #[test]
    fn analyzes_multiple_languages_and_buckets() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("main.rs"), "// comment\nfn main() {}\n\n").unwrap();
        fs::write(dir.path().join("app.py"), "# comment\nprint('hi')\n").unwrap();

        let profiles = LanguageProfiles::new(vec![rust(), python()]).unwrap();
        let report = analyze(dir.path(), &profiles, WalkOptions::new(), None).unwrap();

        let by_name = |name: &str| {
            report
                .per_language
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.counts)
                .unwrap_or_default()
        };

        let rust_counts = by_name("Rust");
        assert_eq!(rust_counts.code, 1);
        assert_eq!(rust_counts.comment, 1);
        assert_eq!(rust_counts.blank, 1);

        let python_counts = by_name("Python");
        assert_eq!(python_counts.code, 1);
        assert_eq!(python_counts.comment, 1);
        assert_eq!(python_counts.blank, 0);

        assert_eq!(report.total_files, 2);
        assert_eq!(report.total.code, 2);
    }

    #[test]
    fn ignores_untracked_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("main.rs"), "fn main() {}\n").unwrap();
        fs::write(dir.path().join("image.png"), "not source").unwrap();

        let profiles = LanguageProfiles::new(vec![rust()]).unwrap();
        let report = analyze(dir.path(), &profiles, WalkOptions::new(), None).unwrap();

        assert_eq!(report.per_language.len(), 1);
        assert_eq!(report.total_files, 1);
        assert_eq!(report.total.code, 1);
    }

    #[test]
    fn resolves_shebang_for_extensionless_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("deploy"),
            "#!/usr/bin/env python\nprint('hi')\n",
        )
        .unwrap();

        let profiles = LanguageProfiles::new(vec![python()]).unwrap();
        let report = analyze(dir.path(), &profiles, WalkOptions::new(), None).unwrap();

        assert_eq!(report.per_language.len(), 1);
        assert_eq!(report.per_language[0].name, "Python");
        // Shebang line is a comment, the print is code.
        assert_eq!(report.per_language[0].counts.code, 1);
        assert_eq!(report.per_language[0].counts.comment, 1);
    }

    #[test]
    fn respects_threads_option() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..8 {
            fs::write(dir.path().join(format!("f{i}.rs")), "fn main() {}\n").unwrap();
        }

        let profiles = LanguageProfiles::new(vec![rust()]).unwrap();
        let single = analyze(dir.path(), &profiles, WalkOptions::new(), Some(1)).unwrap();
        let multi = analyze(dir.path(), &profiles, WalkOptions::new(), Some(4)).unwrap();

        assert_eq!(single, multi);
        assert_eq!(single.total.code, 8);
    }

    #[test]
    fn threads_zero_clamps_to_one() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("f.rs"), "fn main() {}\n").unwrap();

        let profiles = LanguageProfiles::new(vec![rust()]).unwrap();
        let report = analyze(dir.path(), &profiles, WalkOptions::new(), Some(0)).unwrap();
        assert_eq!(report.total.code, 1);
    }

    #[test]
    fn analyze_errors_on_missing_root() {
        let profiles = LanguageProfiles::new(vec![rust()]).unwrap();
        let err = analyze(
            "/definitely/does/not/exist",
            &profiles,
            WalkOptions::new(),
            None,
        )
        .unwrap_err();
        assert!(matches!(err, AnalyzeError::Walk(WalkError::Io(_))));
    }

    #[test]
    fn analyze_empty_directory_yields_empty_report() {
        let dir = tempfile::tempdir().unwrap();
        let profiles = LanguageProfiles::new(vec![rust()]).unwrap();
        let report = analyze(dir.path(), &profiles, WalkOptions::new(), None).unwrap();

        assert!(report.per_language.is_empty());
        assert_eq!(report.total_files, 0);
        assert_eq!(report.total, LineCounts::default());
    }
}
