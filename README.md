# composition

**composition** is a high-performance, opinion-free CLI for analyzing the
language composition of a codebase. It walks a directory tree, classifies every
physical line into one of three buckets — *code*, *comment*, or *blank* — and
reports the totals per language with solid distribution bars.

```
$ composition .
Parsed 29 files in 0.008s

 Language │    Code │ Comment │   Blank │   Total │ Distribution
──────────┼─────────┼─────────┼─────────┼─────────┼─────────────
 Rust     │    3705 │     419 │     554 │    4678 │ ████████████████████
 Markdown │     212 │       0 │      67 │     279 │ ███
 TOML     │      75 │       3 │      10 │      88 │ █
 YAML     │      31 │       2 │       5 │      38 │
 Nix      │      39 │       6 │       7 │      52 │
──────────┼─────────┼─────────┼─────────┼─────────┼─────────────
 Total    │    4062 │     430 │     643 │    5135 │
```

## Highlights

- **Code, comment, and blank buckets** — every line is classified, so you see
  the three kinds of lines separately rather than a single count.
- **String-aware comment detection** — comment markers inside string, character,
  and raw-string literals are not miscounted.
- **Nested block comments** — handled correctly for Rust, Swift, Kotlin, Scala,
  Dart, Haskell, OCaml, Julia, Nim, and more.
- **98 languages out of the box** — a curated catalog with accurate comment
  specs, filename matching (`Dockerfile`, `Makefile`), and shebang detection.
- **Parallel processing** — files are classified in parallel over a rayon
  thread pool.
- **Smart filtering** — respects `.gitignore`, skips dotfiles/dotfolders, and
  applies custom directory and file ignore lists.
- **Full configuration** — a `config.toml` fully controls the languages and
  their comment specs; `dump-default-config` generates a starting point.

## Workspace

`composition` is a Cargo workspace of three crates:

| Crate | Kind | Purpose |
| --- | --- | --- |
| [`composition-core`](crates/composition-core/README.md) | library | The opinion-free engine: walker, classifier, profiles, and the analyze pipeline. Ships **no** defaults and **no** configuration loading. |
| [`composition-defaults`](crates/composition-defaults/README.md) | library | The curated catalog of 98 language definitions (extensions, filenames, shebangs, comment specs). |
| [`composition-cli`](crates/composition-cli/README.md) | binary | The `composition` binary: CLI args, `config.toml` loading, and rendering. |

`composition-core` receives plain data from its caller. Only the CLI reads
`config.toml` and the built-in catalog, then passes the resolved values in.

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

## Usage

```
composition [PATH] [OPTIONS]
```

`PATH` defaults to `.`. For the full CLI reference — flags, subcommands, and the
configuration model — see the [`composition-cli` README](crates/composition-cli/README.md)
and [`docs/configuration.md`](docs/configuration.md).

## Documentation

| Document | Description |
| --- | --- |
| [`crates/composition-cli/README.md`](crates/composition-cli/README.md) | CLI usage and flags. |
| [`crates/composition-core/README.md`](crates/composition-core/README.md) | The engine library API. |
| [`crates/composition-defaults/README.md`](crates/composition-defaults/README.md) | The language catalog. |
| [`docs/configuration.md`](docs/configuration.md) | Full `config.toml` reference. |
| [`CHANGELOG.md`](CHANGELOG.md) | Release history. |
| [`SECURITY.md`](SECURITY.md) | Security policy and reporting. |

## Development

```sh
cargo nextest run          # test (requires cargo-nextest)
cargo test --workspace --doc
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

CI runs formatting, clippy, tests (Ubuntu + macOS), and coverage on every push
and pull request, and a weekly mutation-testing sweep.

## License

[MIT](LICENSE)
