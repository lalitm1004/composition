//! Configuration for the `composition` CLI.
//!
//! [`Config`] is the deserializable shape of `config.toml`. The CLI loads it
//! from the platform config directory (or a `--config` path), overlays it onto
//! the built-in catalog, and passes the fully-resolved values into
//! `composition-core`. The core itself never reads configuration.

use std::{
    fs,
    path::{Path, PathBuf},
};

use composition_core::LanguageProfile;
use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

/// The deserializable configuration.
///
/// Every field falls back to a documented default when absent, so an empty
/// `config.toml` is valid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// Honors `.gitignore` files while walking.
    #[serde(default = "default_true")]
    pub respect_gitignore: bool,

    /// Skips directories whose name starts with `.`.
    #[serde(default = "default_true")]
    pub ignore_dotfolders: bool,

    /// Skips files whose name starts with `.`.
    #[serde(default = "default_true")]
    pub ignore_dotfiles: bool,

    /// Follows symlinks while walking.
    #[serde(default = "default_false")]
    pub follow_symlinks: bool,

    /// Silently skips unreadable entries instead of failing.
    #[serde(default = "default_true")]
    pub skip_errors: bool,

    /// Directory names to prune entirely.
    #[serde(default)]
    pub ignored_directories: Vec<String>,

    /// File names to skip.
    #[serde(default)]
    pub ignored_files: Vec<String>,

    /// The language profiles to analyze.
    #[serde(default)]
    pub tracked: Vec<LanguageProfile>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            ignore_dotfolders: true,
            ignore_dotfiles: true,
            follow_symlinks: false,
            skip_errors: true,
            ignored_directories: vec![
                "node_modules".to_string(),
                "target".to_string(),
                "dist".to_string(),
                "build".to_string(),
                "__pycache__".to_string(),
            ],
            ignored_files: Vec::new(),
            tracked: Vec::new(),
        }
    }
}

impl Config {
    /// Parse a `config.toml` document.
    pub fn from_toml_str(content: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(content)
    }

    /// Load configuration from `path`.
    ///
    /// When the file is missing or invalid, returns the defaults with
    /// `loaded_from_disk == false`, so the caller can fall back to the built-in
    /// catalog.
    pub fn load(path: Option<&Path>) -> Loaded {
        let path = path.map(Path::to_path_buf).unwrap_or_else(default_path);
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(_) => {
                return Loaded {
                    config: Config::default(),
                    loaded_from_disk: false,
                };
            }
        };
        match Self::from_toml_str(&content) {
            Ok(config) => Loaded {
                config,
                loaded_from_disk: true,
            },
            Err(err) => {
                eprintln!("warning: failed to parse {}: {err}", path.display());
                Loaded {
                    config: Config::default(),
                    loaded_from_disk: false,
                }
            }
        }
    }
}

/// The result of [`Config::load`], distinguishing a real config file from the
/// built-in defaults.
#[derive(Debug)]
pub struct Loaded {
    pub config: Config,
    pub loaded_from_disk: bool,
}

/// Write the default configuration, including the full built-in catalog, to
/// `<dir>/config.toml`.
pub fn dump_default(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config {
        tracked: composition_defaults::languages(),
        ..Config::default()
    };

    let mut content = String::from(
        "# Default composition configuration.\n\
         # Edit the [[tracked]] entries below to customize the language catalog.\n\n",
    );
    content.push_str(&toml::to_string_pretty(&config)?);

    fs::create_dir_all(dir)?;
    let path = dir.join("config.toml");
    fs::write(&path, content)?;
    println!("Wrote {}", path.display());
    Ok(())
}

/// The platform-specific default path for `config.toml`.
fn default_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("composition")
        .join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_sane() {
        let config = Config::default();
        assert!(config.respect_gitignore);
        assert!(config.ignore_dotfolders);
        assert!(!config.ignored_directories.is_empty());
        assert!(config.tracked.is_empty());
    }

    #[test]
    fn parses_minimal_toml() {
        let config = Config::from_toml_str("respect_gitignore = false\n").unwrap();
        assert!(!config.respect_gitignore);
        assert!(config.ignore_dotfolders);
    }

    #[test]
    fn parses_tracked_profile_with_comments() {
        let config = Config::from_toml_str(
            r#"
            [[tracked]]
            display = "Rust"
            extensions = ["rs"]

            [tracked.comments]
            line = ["//"]
            "#,
        )
        .unwrap();

        assert_eq!(config.tracked.len(), 1);
        assert_eq!(config.tracked[0].display, "Rust");
        assert_eq!(config.tracked[0].comments.line, vec!["//"]);
    }

    #[test]
    fn load_reports_missing_file() {
        let loaded = Config::load(Some(Path::new("/definitely/not/a/config.toml")));
        assert!(!loaded.loaded_from_disk);
        assert_eq!(loaded.config, Config::default());
    }

    #[test]
    fn load_reports_present_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "respect_gitignore = false\n").unwrap();

        let loaded = Config::load(Some(&path));
        assert!(loaded.loaded_from_disk);
        assert!(!loaded.config.respect_gitignore);
    }

    #[test]
    fn load_reports_invalid_toml_as_missing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "respect_gitignore = [not valid toml").unwrap();

        let loaded = Config::load(Some(&path));
        assert!(!loaded.loaded_from_disk);
        assert_eq!(loaded.config, Config::default());
    }

    #[test]
    fn dump_default_writes_reloadable_config() {
        let dir = tempfile::tempdir().unwrap();
        dump_default(dir.path()).unwrap();

        let path = dir.path().join("config.toml");
        assert!(path.exists());

        let loaded = Config::load(Some(&path));
        assert!(loaded.loaded_from_disk);
        assert_eq!(
            loaded.config.tracked.len(),
            composition_defaults::languages().len()
        );
        assert!(loaded.config.respect_gitignore);
    }

    #[test]
    fn dump_default_creates_nested_directory() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("a/b/c");
        dump_default(&nested).unwrap();
        assert!(nested.join("config.toml").exists());
    }
}
