# composition

A high-performance, opinion-free tool for analyzing the language composition of
a codebase. It walks a directory tree, classifies every physical line into one
of three buckets, and reports the totals per language.

```
$ composition .
Parsed 28 files in 0.002s
 Language │    Code │ Comment │   Blank │   Total │ Distribution             
──────────┼─────────┼─────────┼─────────┼─────────┼──────────────────────────
 Rust     │    3705 │     419 │     554 │    4678 │ ████████████████████████ 
 Markdown │      86 │       0 │      28 │     114 │ █                        
 TOML     │      75 │       3 │      10 │      88 │                          
 Nix      │      39 │       6 │       7 │      52 │                          
 Just     │      14 │       1 │       7 │      22 │                          
──────────┼─────────┼─────────┼─────────┼─────────┼──────────────────────────
 Total    │    3919 │     429 │     606 │    4954 │
```

## Buckets

Every line falls into exactly one bucket:

- **Code** - contains at least one code token (a trailing comment does not
  change this).
- **Comment** - the entire non-whitespace content is a comment.
- **Blank** - empty or whitespace-only.

Comment detection is string-aware: comment markers inside string, character, and
raw-string literals are not miscounted. Block comments (including nested block
comments for Rust, Swift, Kotlin, Scala, Dart, Haskell, OCaml, and Julia),
docstrings, and shebangs are handled per language.

## Workspace

```
crates/
  composition-core/      the opinion-free engine: walker, classifier, profile
                         registry, and analyze pipeline. No defaults, no
                         language catalog, no configuration loading.
  composition-defaults/  a curated catalog of language definitions
                         (extensions, filenames, shebangs, and comment specs).
  composition-cli/       the `composition` binary: CLI args, config.toml
                         loading, and rendering.
```

`composition-core` receives plain data from its caller. Only the CLI reads
`config.toml` and the built-in catalog, then passes the resolved values in.

## Usage

A Nix flake dev shell pins the Rust toolchain and test tooling:

```sh
nix develop
cargo run --release -- <path>
```

## Configuration

`composition` uses the built-in language catalog by default. If a `config.toml`
is present (at `~/.config/composition/config.toml` on Linux, or via
`--config PATH`), it is used *instead* of the built-in catalog, not merged with
it.

Generate a complete, editable starting config with:

```sh
composition dump-default-config ~/.config/composition
```

A `config.toml` fully specifies the languages to analyze via `[[tracked]]`
entries, each with its own comment spec:

```toml
respect_gitignore = true
ignore_dotfolders = true
ignore_dotfiles = true
follow_symlinks = false
skip_errors = true

ignored_directories = ["node_modules", "target", "dist", "build"]
ignored_files = []

[[tracked]]
display = "Rust"
extensions = ["rs"]

[tracked.comments]
line = ["//"]

[[tracked.comments.block]]
start = "/*"
end = "*/"
nestable = true
```

Absent settings fall back to their defaults; `tracked` is the complete list of
languages to analyze.

## Development

```sh
just test    # cargo nextest run
just lint    # cargo clippy --workspace --all-targets
just fmt     # cargo fmt --all
just run     # cargo run -- .
```

## License

MIT
