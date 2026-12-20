# composition-cli

The `composition` binary — a high-performance, opinion-free CLI for analyzing
and displaying the language composition of a codebase.

It wires together the [`composition-core`](../composition-core/README.md) engine
and the [`composition-defaults`](../composition-defaults/README.md) catalog, owns
`config.toml` loading, and renders the results as a bordered table with solid
distribution bars.

## Install

```bash
cargo install composition-cli --locked
```

Or build from source:

```bash
git clone https://github.com/lalitm1004/composition.git
cd composition
cargo build --release
# built binary at ./target/release/composition
```

## Usage

```
composition [PATH] [OPTIONS]
```

`PATH` defaults to `.`.

| Flag / Argument | Type | Default | Description |
| --- | --- | --- | --- |
| `PATH` | `Path` | `.` | Directory to analyze. |
| `--threads N` | `Optional<usize>` | (auto) | Threads to use for classification. |
| `--scale-bar F` | `Optional<float>` | `1.0` | Scale factor for the contribution bar. |
| `--bar-width N` | `Optional<usize>` | `50` | Maximum width of the distribution bar. |
| `--config PATH` | `Optional<Path>` | (platform) | Path to a `config.toml`. |
| `--respect-gitignore` | `Optional<bool>` | *config* | Override honoring `.gitignore` files. |
| `--ignore-dotfolders` | `Optional<bool>` | *config* | Override ignoring dotfolders. |
| `--ignore-dotfiles` | `Optional<bool>` | *config* | Override ignoring dotfiles. |
| `--follow-symlinks` | `Optional<bool>` | *config* | Override following symlinks. |

Subcommands:

| Command | Description |
| --- | --- |
| `dump-default-config <DIR>` | Write the default config to `<DIR>/config.toml`. |

> *config*: defaults to the value defined in `config.toml` (or its default).
> Command-line flags take precedence over values in `config.toml`.

## Configuration

`composition` ships with the built-in 98-language catalog, so it works with no
configuration. To customize it, generate a complete `config.toml`:

```bash
composition dump-default-config ~/.config/composition
```

When a `config.toml` is present, it is used *instead of* the built-in catalog,
not merged with it. See [`docs/configuration.md`](../../docs/configuration.md)
for the full reference.

## License

[MIT](../../LICENSE)
