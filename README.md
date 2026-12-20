# composition

A high-performance, opinion-free tool for analyzing the language composition of
a codebase. It walks a directory tree, classifies every physical line into one
of three buckets, and reports the totals per language.

```
$ composition .
Parsed 21 files in 0.007s

Language               Code    Comment      Blank      Total
Rust                   3116        350        449       3915  ########################################
TOML                     69          3         10         82  #

Total                  3185        353        459       3997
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
                         loading, catalog overlay, and rendering.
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

The CLI loads `config.toml` from the platform config directory
(`~/.config/composition/config.toml` on Linux) or from `--config PATH`. Every
field is optional. Built-in languages can be dropped by name and extended or
overridden with your own profiles, including their comment specs:

```toml
respect_gitignore = true
ignore_dotfolders = true
ignore_dotfiles = true
follow_symlinks = false
skip_errors = true

ignored_directories = ["node_modules", "target", "dist", "build"]
ignored_files = []

# Drop a built-in language.
remove = ["Makefile"]

# Override Rust or add a new language.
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

`tracked` entries replace a built-in of the same `display` name, or append when
the name is new.

## Development

```sh
just test    # cargo nextest run
just lint    # cargo clippy --workspace --all-targets
just fmt     # cargo fmt --all
just run     # cargo run -- .
```

## License

MIT
