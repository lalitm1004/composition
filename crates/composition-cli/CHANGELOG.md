# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.0.0](https://github.com/lalitm1004/composition/compare/v2.1.1...v3.0.0) - 2026-12-21

### Added

- *(cli)* add dump-default-config command
- *(cli)* add loading spinner
- *(cli)* render bordered table with solid distribution bars
- *(cli)* add configuration, catalog overlay, and display

### Other

- drop redundant package.homepage field
- add READMEs, changelog, and release scaffolding
- apply rustfmt
- *(cli)* add end-to-end integration tests for the composition binary
- cover error paths and edge cases
- *(cli)* make display render to a string and test its output
- lift shared helpers into per-crate utils modules
- *(cli)* use indicatif for the loading spinner
- *(cli)* make config.toml replace the built-in catalog
- scaffold v3.0.0 workspace (core + defaults + cli)
- initial commit
