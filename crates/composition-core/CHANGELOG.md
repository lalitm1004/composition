# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.0.0](https://github.com/lalitm1004/composition/releases/tag/composition-core-v3.0.0) - 2026-12-21

### Added

- *(core)* add end-to-end analyze pipeline
- *(core)* add filesystem walker
- *(core)* add compiled language profile registry
- *(core)* add byte-based code/comment/blank classifier
- *(core)* define the analysis data model

### Other

- drop redundant package.homepage field
- add READMEs, changelog, and release scaffolding
- apply rustfmt
- *(core)* widen walker oracle to filenames globs and gitignore
- *(core)* remove unused FileStats type
- cover error paths and edge cases
- *(core)* strengthen classifier tests with edge cases and property tests
- lift shared helpers into per-crate utils modules
- *(core)* match delimiters with aho-corasick
- *(core)* stream files into rayon with par_bridge
- *(core)* use bstr for byte-string line handling
- add justfile and remove redundant per-crate gitignore
- scaffold v3.0.0 workspace (core + defaults + cli)
- initial commit
