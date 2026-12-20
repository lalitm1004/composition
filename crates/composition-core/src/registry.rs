//! Compiled language profile registry: validates profiles and resolves files.
//!
//! [`LanguageProfiles`] is the compiled form of a [`Vec<LanguageProfile>`]. It
//! validates every profile (failing fast on ambiguity), compiles each comment
//! spec once, and resolves a file to its owning profile by extension, filename
//! glob, or shebang.

use std::collections::HashMap;
use std::path::Path;

use globset::{Glob, GlobMatcher};

use crate::classify::{CompileError, CompiledCommentSpec};
use crate::profile::LanguageProfile;

/// Errors produced while validating language profiles.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    #[error("at least one language profile is required")]
    EmptyProfiles,

    #[error("language profile display name must not be empty")]
    EmptyDisplay,

    #[error("language profile '{0}' has no extensions, filenames, or shebangs")]
    EmptyMatches(String),

    #[error("duplicate language profile display name '{0}'")]
    DuplicateDisplay(String),

    #[error("extension '{extension}' is claimed by both '{first}' and '{second}'")]
    DuplicateExtension {
        extension: String,
        first: String,
        second: String,
    },

    #[error("filename pattern '{filename}' is claimed by both '{first}' and '{second}'")]
    DuplicateFilename {
        filename: String,
        first: String,
        second: String,
    },

    #[error("shebang pattern '{shebang}' is claimed by both '{first}' and '{second}'")]
    DuplicateShebang {
        shebang: String,
        first: String,
        second: String,
    },

    #[error("invalid filename pattern for '{profile}': {source}")]
    InvalidFilenameGlob {
        profile: String,
        #[source]
        source: globset::Error,
    },

    #[error("invalid comment spec for '{profile}': {source}")]
    InvalidCommentSpec {
        profile: String,
        #[source]
        source: CompileError,
    },
}

/// A validated, compiled language profile.
///
/// Produced by [`LanguageProfiles::new`]; fields are read-only so callers can
/// rely on normalized extensions and compiled matchers.
#[derive(Debug, Clone)]
pub struct CompiledProfile {
    display: String,
    extensions: Vec<String>,
    filenames: Vec<String>,
    shebangs: Vec<String>,
    comment: CompiledCommentSpec,
}

impl CompiledProfile {
    /// The display label.
    pub fn display(&self) -> &str {
        &self.display
    }

    /// The normalized extensions (lowercase, no leading dot).
    pub fn extensions(&self) -> &[String] {
        &self.extensions
    }

    /// The filename glob patterns.
    pub fn filenames(&self) -> &[String] {
        &self.filenames
    }

    /// The normalized shebang patterns (no `#!` prefix).
    pub fn shebangs(&self) -> &[String] {
        &self.shebangs
    }

    /// The compiled comment spec used to classify lines of this language.
    pub fn comment(&self) -> &CompiledCommentSpec {
        &self.comment
    }
}

/// A validated registry of language profiles with file lookup.
///
/// Construction (via [`LanguageProfiles::new`] or `TryFrom`) fails fast on
/// ambiguous or malformed profiles, so a [`LanguageProfiles`] in hand is always
/// internally consistent.
#[derive(Debug, Clone)]
pub struct LanguageProfiles {
    profiles: Vec<CompiledProfile>,
    by_extension: HashMap<String, usize>,
    by_filename: Vec<(GlobMatcher, usize)>,
    by_shebang: Vec<(String, usize)>,
}

impl LanguageProfiles {
    /// Validate and compile a set of language profiles.
    pub fn new(profiles: Vec<LanguageProfile>) -> Result<Self, ProfileError> {
        if profiles.is_empty() {
            return Err(ProfileError::EmptyProfiles);
        }

        let mut compiled = Vec::with_capacity(profiles.len());
        let mut by_extension: HashMap<String, usize> = HashMap::new();
        let mut by_filename: Vec<(GlobMatcher, usize)> = Vec::new();
        let mut by_shebang: Vec<(String, usize)> = Vec::new();
        let mut seen_filenames: HashMap<String, usize> = HashMap::new();
        let mut seen_shebangs: HashMap<String, usize> = HashMap::new();

        for (index, profile) in profiles.into_iter().enumerate() {
            let display = profile.display.trim().to_string();
            if display.is_empty() {
                return Err(ProfileError::EmptyDisplay);
            }
            if compiled
                .iter()
                .any(|p: &CompiledProfile| p.display == display)
            {
                return Err(ProfileError::DuplicateDisplay(display));
            }

            let extensions = normalize_extensions(&profile.extensions);
            let filenames = normalize_patterns(&profile.filenames);
            let shebangs = normalize_shebangs(&profile.shebangs);

            if extensions.is_empty() && filenames.is_empty() && shebangs.is_empty() {
                return Err(ProfileError::EmptyMatches(display));
            }

            for extension in &extensions {
                if let Some(&owner) = by_extension.get(extension) {
                    return Err(ProfileError::DuplicateExtension {
                        extension: extension.clone(),
                        first: compiled[owner].display.clone(),
                        second: display.clone(),
                    });
                }
            }

            for filename in &filenames {
                if let Some(&owner) = seen_filenames.get(filename) {
                    return Err(ProfileError::DuplicateFilename {
                        filename: filename.clone(),
                        first: compiled[owner].display.clone(),
                        second: display.clone(),
                    });
                }

                let matcher = Glob::new(filename)
                    .map_err(|source| ProfileError::InvalidFilenameGlob {
                        profile: display.clone(),
                        source,
                    })?
                    .compile_matcher();
                by_filename.push((matcher, index));
                seen_filenames.insert(filename.clone(), index);
            }

            for shebang in &shebangs {
                if let Some(&owner) = seen_shebangs.get(shebang) {
                    return Err(ProfileError::DuplicateShebang {
                        shebang: shebang.clone(),
                        first: compiled[owner].display.clone(),
                        second: display.clone(),
                    });
                }
                by_shebang.push((shebang.clone(), index));
                seen_shebangs.insert(shebang.clone(), index);
            }

            let comment = CompiledCommentSpec::compile(&profile.comments).map_err(|source| {
                ProfileError::InvalidCommentSpec {
                    profile: display.clone(),
                    source,
                }
            })?;

            for extension in &extensions {
                by_extension.insert(extension.clone(), index);
            }

            compiled.push(CompiledProfile {
                display,
                extensions,
                filenames,
                shebangs,
                comment,
            });
        }

        Ok(Self {
            profiles: compiled,
            by_extension,
            by_filename,
            by_shebang,
        })
    }

    /// Resolve the profile owning `path`, by extension first and then by
    /// filename pattern (for extensionless files like `Makefile`).
    pub fn resolve(&self, path: &Path) -> Option<&CompiledProfile> {
        if let Some(extension) = path.extension().and_then(|e| e.to_str())
            && let Some(&index) = self.by_extension.get(&extension.to_lowercase())
        {
            return Some(&self.profiles[index]);
        }

        if let Some(name) = path.file_name().and_then(|n| n.to_str())
            && let Some(&index) = self
                .by_filename
                .iter()
                .find(|(matcher, _)| matcher.is_match(name))
                .map(|(_, index)| index)
        {
            return Some(&self.profiles[index]);
        }

        None
    }

    /// Resolve the profile owning a shebang line.
    ///
    /// `first_line` is the raw first line of a file (for example
    /// `b"#!/usr/bin/env python3"`). A leading `#!` and surrounding whitespace
    /// are ignored, and patterns are matched as literal prefixes of the rest.
    pub fn resolve_shebang(&self, first_line: &[u8]) -> Option<&CompiledProfile> {
        let line = std::str::from_utf8(first_line).ok()?;
        let rest = line.strip_prefix("#!")?.trim_start();

        self.by_shebang
            .iter()
            .find(|(pattern, _)| rest.starts_with(pattern.as_str()))
            .map(|(_, index)| &self.profiles[*index])
    }

    /// Look up the profile owning `extension`, ignoring case and a leading dot.
    pub fn get(&self, extension: &str) -> Option<&CompiledProfile> {
        let extension = extension.trim_start_matches('.').to_lowercase();
        self.by_extension
            .get(&extension)
            .map(|&index| &self.profiles[index])
    }

    /// The union of all tracked extensions, for use as a walker allow-list.
    pub fn extensions(&self) -> impl Iterator<Item = &str> {
        self.by_extension.keys().map(String::as_str)
    }

    /// The union of all tracked filename patterns.
    pub fn filenames(&self) -> impl Iterator<Item = &str> {
        self.profiles
            .iter()
            .flat_map(|profile| profile.filenames.iter().map(String::as_str))
    }

    /// The union of all tracked shebang patterns.
    pub fn shebangs(&self) -> impl Iterator<Item = &str> {
        self.profiles
            .iter()
            .flat_map(|profile| profile.shebangs.iter().map(String::as_str))
    }

    /// Iterate over the compiled profiles in configuration order.
    pub fn iter(&self) -> impl Iterator<Item = &CompiledProfile> {
        self.profiles.iter()
    }

    /// The number of profiles.
    pub fn len(&self) -> usize {
        self.profiles.len()
    }

    /// Whether there are no profiles.
    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }
}

impl TryFrom<Vec<LanguageProfile>> for LanguageProfiles {
    type Error = ProfileError;

    fn try_from(profiles: Vec<LanguageProfile>) -> Result<Self, Self::Error> {
        Self::new(profiles)
    }
}

/// Trim leading dots, lowercase, and drop duplicates while preserving order.
fn normalize_extensions(extensions: &[String]) -> Vec<String> {
    let mut normalized = Vec::with_capacity(extensions.len());
    for extension in extensions {
        let extension = extension.trim().trim_start_matches('.').to_lowercase();
        if !extension.is_empty() && !normalized.contains(&extension) {
            normalized.push(extension);
        }
    }
    normalized
}

/// Trim and drop duplicates while preserving order.
fn normalize_patterns(patterns: &[String]) -> Vec<String> {
    let mut normalized = Vec::with_capacity(patterns.len());
    for pattern in patterns {
        let pattern = pattern.trim();
        if !pattern.is_empty() && !normalized.iter().any(|p| p == pattern) {
            normalized.push(pattern.to_string());
        }
    }
    normalized
}

/// Strip a leading `#!` and surrounding whitespace, and drop duplicates.
fn normalize_shebangs(shebangs: &[String]) -> Vec<String> {
    let mut normalized = Vec::with_capacity(shebangs.len());
    for shebang in shebangs {
        let shebang = shebang.trim().strip_prefix("#!").unwrap_or(shebang.trim());
        let shebang = shebang.trim_start();
        if !shebang.is_empty() && !normalized.iter().any(|s| s == shebang) {
            normalized.push(shebang.to_string());
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{CommentSpec, StringSpec};

    fn empty() -> LanguageProfile {
        LanguageProfile {
            display: String::new(),
            extensions: Vec::new(),
            filenames: Vec::new(),
            shebangs: Vec::new(),
            comments: CommentSpec::default(),
        }
    }

    fn profile(display: &str, extensions: &[&str]) -> LanguageProfile {
        LanguageProfile {
            display: display.to_string(),
            extensions: extensions.iter().map(|s| s.to_string()).collect(),
            ..empty()
        }
    }

    fn filename_profile(display: &str, filenames: &[&str]) -> LanguageProfile {
        LanguageProfile {
            display: display.to_string(),
            filenames: filenames.iter().map(|s| s.to_string()).collect(),
            ..empty()
        }
    }

    fn shebang_profile(display: &str, shebangs: &[&str]) -> LanguageProfile {
        LanguageProfile {
            display: display.to_string(),
            shebangs: shebangs.iter().map(|s| s.to_string()).collect(),
            ..empty()
        }
    }

    fn python_profile() -> LanguageProfile {
        LanguageProfile {
            display: "Python".to_string(),
            extensions: vec!["py".to_string()],
            shebangs: vec!["/usr/bin/env python".to_string()],
            comments: CommentSpec {
                line: vec!["#".to_string()],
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

    #[test]
    fn resolves_by_extension_case_insensitive() {
        let profiles = LanguageProfiles::new(vec![profile("Rust", &["rs"])]).unwrap();
        assert_eq!(profiles.get("rs").unwrap().display(), "Rust");
        assert_eq!(profiles.get(".RS").unwrap().display(), "Rust");
        assert!(profiles.get("toml").is_none());
    }

    #[test]
    fn resolves_by_filename() {
        let profiles =
            LanguageProfiles::new(vec![filename_profile("Dockerfile", &["Dockerfile*"])]).unwrap();

        assert_eq!(
            profiles.resolve(Path::new("Dockerfile")).unwrap().display(),
            "Dockerfile"
        );
        assert_eq!(
            profiles
                .resolve(Path::new("Dockerfile.dev"))
                .unwrap()
                .display(),
            "Dockerfile"
        );
    }

    #[test]
    fn resolves_extension_before_filename() {
        let profiles = LanguageProfiles::new(vec![
            profile("Rust", &["rs"]),
            filename_profile("Makefile", &["Makefile"]),
        ])
        .unwrap();

        assert_eq!(
            profiles.resolve(Path::new("foo.rs")).unwrap().display(),
            "Rust"
        );
        assert_eq!(
            profiles.resolve(Path::new("Makefile")).unwrap().display(),
            "Makefile"
        );
    }

    #[test]
    fn resolves_shebang_by_prefix() {
        let profiles = LanguageProfiles::new(vec![python_profile()]).unwrap();

        assert_eq!(
            profiles
                .resolve_shebang(b"#!/usr/bin/env python3\n")
                .unwrap()
                .display(),
            "Python"
        );
        assert_eq!(
            profiles
                .resolve_shebang(b"#!/usr/bin/env python -O\n")
                .unwrap()
                .display(),
            "Python"
        );
        assert!(profiles.resolve_shebang(b"#!/bin/sh\n").is_none());
        assert!(profiles.resolve_shebang(b"not a shebang\n").is_none());
    }

    #[test]
    fn shebang_only_profile_resolves_extensionless_files() {
        let profiles =
            LanguageProfiles::new(vec![shebang_profile("Python", &["/usr/bin/env python"])])
                .unwrap();

        assert!(profiles.resolve(Path::new("script")).is_none());
        assert_eq!(
            profiles
                .resolve_shebang(b"#!/usr/bin/env python\n")
                .unwrap()
                .display(),
            "Python"
        );
    }

    #[test]
    fn rejects_empty_profile_list() {
        assert_eq!(
            LanguageProfiles::new(Vec::new()).unwrap_err(),
            ProfileError::EmptyProfiles
        );
    }

    #[test]
    fn rejects_duplicate_display() {
        let err = LanguageProfiles::new(vec![profile("Rust", &["rs"]), profile("Rust", &["rb"])])
            .unwrap_err();
        assert!(matches!(err, ProfileError::DuplicateDisplay(name) if name == "Rust"));
    }

    #[test]
    fn rejects_duplicate_extension() {
        let err =
            LanguageProfiles::new(vec![profile("C", &["h"]), profile("C++", &["h"])]).unwrap_err();
        assert!(matches!(err, ProfileError::DuplicateExtension { .. }));
    }

    #[test]
    fn rejects_duplicate_filename() {
        let err = LanguageProfiles::new(vec![
            filename_profile("Dockerfile", &["Dockerfile"]),
            filename_profile("Containerfile", &["Dockerfile"]),
        ])
        .unwrap_err();
        assert!(matches!(err, ProfileError::DuplicateFilename { .. }));
    }

    #[test]
    fn rejects_duplicate_shebang() {
        let err = LanguageProfiles::new(vec![
            shebang_profile("Python", &["/usr/bin/env python"]),
            shebang_profile("Python3", &["/usr/bin/env python"]),
        ])
        .unwrap_err();
        assert!(matches!(err, ProfileError::DuplicateShebang { .. }));
    }

    #[test]
    fn rejects_empty_display_and_matches() {
        assert!(matches!(
            LanguageProfiles::new(vec![profile("   ", &["rs"])]).unwrap_err(),
            ProfileError::EmptyDisplay
        ));
        assert!(matches!(
            LanguageProfiles::new(vec![profile("Empty", &[])]).unwrap_err(),
            ProfileError::EmptyMatches(_)
        ));
    }

    #[test]
    fn rejects_invalid_filename_glob() {
        let err = LanguageProfiles::new(vec![filename_profile("Bad", &["["])]).unwrap_err();
        assert!(matches!(err, ProfileError::InvalidFilenameGlob { .. }));
    }

    #[test]
    fn rejects_invalid_comment_spec() {
        let mut p = profile("Bad", &["rs"]);
        p.comments.line = vec!["".to_string()];
        let err = LanguageProfiles::new(vec![p]).unwrap_err();
        assert!(matches!(err, ProfileError::InvalidCommentSpec { .. }));
    }
}
