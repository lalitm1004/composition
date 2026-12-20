<div align="center">

![](./.github/assets/composition.png)

</div>

# composition

**composition** is a high-performance, opinion-free CLI tool for analyzing and
displaying the language composition of a codebase. It walks a directory tree,
classifies every physical line into one of three buckets, and reports the
totals per language.

```
$ composition .
Parsed 29 files in 0.008s

 Language │    Code │ Comment │   Blank │   Total │ Distribution
──────────┼─────────┼─────────┼─────────┼─────────┼─────────────
 Rust     │    3705 │     419 │     554 │    4678 │ ████████████████████
 Markdown │     212 │       0 │      67 │     279 │ ███
 TOML     │      75 │       3 │      10 │      88 │ █
 Nix      │      39 │       6 │       7 │      52 │
 Just     │      14 │       1 │       7 │      22 │
──────────┼─────────┼─────────┼─────────┼─────────┼─────────────
 Total    │    4045 │     429 │     645 │    5119 │
```

# Features

- **Code, comment, and blank buckets** - Every line is classified into one of
  three buckets, so you see code, comment, and blank lines separately rather
  than a single count.
- **String-aware comment detection** - Comment markers inside string, character,
  and raw-string literals are not miscounted.
- **Nested block comments** - Handled correctly for Rust, Swift, Kotlin, Scala,
  Dart, Haskell, OCaml, Julia, Nim, and more.
- **98 languages out of the box** - A curated catalog with accurate comment
  specs, filename matching (`Dockerfile`, `Makefile`), and shebang detection.
- **Parallel processing** - Files are classified in parallel over a rayon
  thread pool.
- **Smart filtering** - Respects `.gitignore`, skips dotfiles/dotfolders, and
  applies custom directory and file ignore lists.
- **Solid distribution bars** - A progress-bar view of each language's share of
  the code, with configurable width and scale.
- **Full configuration** - A `config.toml` fully controls the languages and
  their comment specs; `dump-default-config` generates a starting point.

# Setup

## Install

- **crates.io**

  ```bash
  cargo install composition-cli --locked
  ```

- **Build from source**

  ```bash
  git clone https://github.com/lalitm1004/composition.git
  cd composition
  cargo build --release
  # built binary at ./target/release/composition
  ```

- **Nix (flake)**

  ```bash
  nix develop        # dev shell with a pinned Rust toolchain
  cargo run -- <path>
  ```

## Configuration

`composition` ships with a built-in catalog of 98 languages, so it works with
no configuration. To customize it, generate a complete `config.toml`:

```bash
composition dump-default-config ~/.config/composition
```

When a `config.toml` is present, it is used *instead of* the built-in catalog,
not merged with it. See [docs/configuration.md](docs/configuration.md) for the
full reference.

# Usage

```
composition [PATH] [OPTIONS]
```

| Flag / Argument       | Type              | Default    | Description                                      |
| --------------------- | ----------------- | ---------- | ------------------------------------------------ |
| `PATH`                | `Path`            | `.`        | Directory to analyze.                            |
| `--threads N`         | `Optional<usize>` | (auto)     | Threads to use for classification.               |
| `--scale-bar F`       | `Optional<float>` | `1.0`      | Scale factor for the contribution bar.           |
| `--bar-width N`       | `Optional<usize>` | `50`       | Maximum width of the distribution bar.           |
| `--config PATH`       | `Optional<Path>`  | (platform) | Path to a `config.toml`.                         |
| `--respect-gitignore` | `Optional<bool>`  | *config*   | Override honoring `.gitignore` files.            |
| `--ignore-dotfolders` | `Optional<bool>`  | *config*   | Override ignoring dotfolders.                    |
| `--ignore-dotfiles`   | `Optional<bool>`  | *config*   | Override ignoring dotfiles.                      |
| `--follow-symlinks`   | `Optional<bool>`  | *config*   | Override following symlinks.                     |

Commands:

| Command                     | Description                                      |
| --------------------------- | ------------------------------------------------ |
| `dump-default-config <DIR>` | Write the default config to `<DIR>/config.toml`. |

> *config*: Defaults to the value defined in `config.toml` (or its default).

> **NOTE**: command-line flags take precedence over values in `config.toml`.

# Buckets

Every physical line falls into exactly one bucket:

- **Code** - contains at least one code token (a trailing comment does not
  change this).
- **Comment** - the entire non-whitespace content is a comment.
- **Blank** - empty or whitespace-only.

# Workspace

```
crates/
  composition-core/      the opinion-free engine: walker, classifier, profile
                         registry, and analyze pipeline. No defaults, no
                         language catalog, no configuration loading.
  composition-defaults/  the curated catalog of 98 language definitions
                         (extensions, filenames, shebangs, comment specs).
  composition-cli/       the `composition` binary: CLI args, config.toml
                         loading, and rendering.
```

`composition-core` receives plain data from its caller. Only the CLI reads
`config.toml` and the built-in catalog, then passes the resolved values in.

# Development

```sh
just test    # cargo nextest run
just lint    # cargo clippy --workspace --all-targets
just fmt     # cargo fmt --all
just run     # cargo run -- .
```

# License

[MIT](LICENSE)
