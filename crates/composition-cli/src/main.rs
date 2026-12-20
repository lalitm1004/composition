mod cli;
mod config;
mod display;
mod spinner;
mod utils;

use std::{error::Error, time::Instant};

use clap::Parser;
use composition_core::{LanguageProfiles, WalkOptions, analyze};

use cli::{Cli, Command};
use config::Config;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    if let Some(command) = &cli.command {
        return match command {
            Command::DumpDefaultConfig { path } => config::dump_default(path),
        };
    }

    let loaded = Config::load(cli.config.as_deref());
    let languages = if loaded.loaded_from_disk {
        loaded.config.tracked.clone()
    } else {
        composition_defaults::languages()
    };
    let profiles = LanguageProfiles::new(languages)?;

    let walk = build_walk_options(&loaded.config, &cli);

    let start = Instant::now();
    let report = spinner::with_spinner("Analyzing...", || {
        analyze(&cli.path, &profiles, walk, cli.threads)
    })?;
    let elapsed = start.elapsed();

    println!(
        "Parsed {} files in {:.3}s",
        report.total_files,
        elapsed.as_secs_f64()
    );
    display::display(&report, cli.scale_bar, cli.bar_width);

    Ok(())
}

fn build_walk_options(config: &Config, cli: &Cli) -> WalkOptions {
    WalkOptions::new()
        .respect_gitignore(cli.respect_gitignore.unwrap_or(config.respect_gitignore))
        .ignore_dotfolders(cli.ignore_dotfolders.unwrap_or(config.ignore_dotfolders))
        .ignore_dotfiles(cli.ignore_dotfiles.unwrap_or(config.ignore_dotfiles))
        .follow_symlinks(cli.follow_symlinks.unwrap_or(config.follow_symlinks))
        .skip_errors(config.skip_errors)
        .blacklist_dirs(config.ignored_directories.iter().map(String::as_str))
        .blacklist_files(config.ignored_files.iter().map(String::as_str))
}
