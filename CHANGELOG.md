# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.0.0] - 2026-12-21

### Added

- A complete rewrite as a modular three-crate workspace:
  - `composition-core` — the opinion-free engine (walker, classifier, profiles,
    and analyze pipeline) with no built-in defaults.
  - `composition-defaults` — a curated catalog of **98 language definitions**
    with accurate comment specs, filename globs (`Dockerfile`, `Makefile`), and
    shebang detection.
  - `composition-cli` — the `composition` binary.
- Code/comment/blank line classification with **string-aware comment detection**
  (markers inside string, character, and raw-string literals are not miscounted)
  and **nested block comments** (Rust, Swift, Kotlin, Scala, Dart, Haskell,
  OCaml, Julia, Nim, and more).
- **Parallel classification** over a rayon thread pool.
- Byte-based line handling (`bstr`) and `aho-corasick` delimiter matching.
- Walking controls: `.gitignore` respect, dotfile/dotfolder ignore, symlink
  following, and configurable ignore lists.
- A `config.toml` model (all-or-nothing catalog replacement) with the
  `dump-default-config` subcommand to generate a starting config.
- A bordered table renderer with solid distribution bars and an indicatif
  loading spinner.
- A comprehensive test suite: unit tests, property tests (proptest), golden
  classification cases, and CLI end-to-end tests (assert_cmd + insta snapshots).
- CI: formatting, clippy, tests (Ubuntu + macOS), coverage (Codecov), and a
  weekly mutation-testing sweep.

### Changed

- `composition-cli` is now a **binary-only** crate; the engine and catalog moved
  into the `composition-core` and `composition-defaults` libraries.
- The `config.toml` model is all-or-nothing: when present, it *replaces* the
  built-in catalog rather than overlaying it.

### Removed

- The `justfile` task runner (the Nix dev shell now provides `cargo-nextest` and
  `cargo-watch` directly).
- The library target previously bundled inside the `composition-cli` crate.

## [2.1.1] - 2025-11-29

Prior releases (2.x) were a single `composition-cli` crate. See the
[repository history](https://github.com/lalitm1004/composition) for details.
