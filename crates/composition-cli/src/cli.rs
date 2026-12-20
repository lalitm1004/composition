//! Command-line interface for the `composition` binary.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Analyze the language composition of a codebase.
#[derive(Debug, Parser)]
#[command(name = "composition", version, about)]
pub struct Cli {
    /// Directory to analyze.
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Number of threads to use for classification (default: available parallelism).
    #[arg(long, value_name = "N")]
    pub threads: Option<usize>,

    /// Scale factor for the contribution bar.
    #[arg(long, default_value_t = 1.0)]
    pub scale_bar: f32,

    /// Maximum width of the distribution bar, in characters.
    #[arg(long, value_name = "N", default_value_t = 50)]
    pub bar_width: usize,

    /// Path to a config.toml (defaults to the platform config directory).
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Override honoring .gitignore files.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pub respect_gitignore: Option<bool>,

    /// Override ignoring dotfolders (directories starting with `.`).
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pub ignore_dotfolders: Option<bool>,

    /// Override ignoring dotfiles (files starting with `.`).
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pub ignore_dotfiles: Option<bool>,

    /// Override following symlinks.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pub follow_symlinks: Option<bool>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Write the default configuration to a config.toml file.
    DumpDefaultConfig {
        /// Directory to write config.toml into.
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_path_and_threads() {
        let cli = Cli::try_parse_from(["composition"]).unwrap();
        assert_eq!(cli.path, PathBuf::from("."));
        assert_eq!(cli.threads, None);
        assert_eq!(cli.scale_bar, 1.0);
        assert_eq!(cli.bar_width, 50);
    }

    #[test]
    fn parses_threads() {
        let cli = Cli::try_parse_from(["composition", "--threads", "8"]).unwrap();
        assert_eq!(cli.threads, Some(8));
    }

    #[test]
    fn override_flags_are_none_by_default() {
        let cli = Cli::try_parse_from(["composition"]).unwrap();
        assert_eq!(cli.respect_gitignore, None);
        assert_eq!(cli.ignore_dotfolders, None);
        assert_eq!(cli.ignore_dotfiles, None);
        assert_eq!(cli.follow_symlinks, None);
    }

    #[test]
    fn parses_dump_default_config_command() {
        let cli = Cli::try_parse_from(["composition", "dump-default-config", "/tmp/foo"]).unwrap();
        match cli.command {
            Some(Command::DumpDefaultConfig { path }) => {
                assert_eq!(path, PathBuf::from("/tmp/foo"))
            }
            _ => panic!("expected dump-default-config command"),
        }
    }
}
