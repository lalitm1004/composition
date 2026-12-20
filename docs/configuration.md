# Configuration

`composition` ships with a built-in catalog of 98 languages, so it runs with no
configuration. A `config.toml` lets you override that catalog and the walking
behavior.

The model is all-or-nothing:

- **No `config.toml`** - the built-in catalog and default settings are used.
- **`config.toml` present** - only that file is used. Its `[[tracked]]` entries
  are the *complete* list of languages to analyze.

Generate a complete, editable starting config with:

```bash
composition dump-default-config <dir>
```

## Location

| Platform  | Path                                                |
| --------- | --------------------------------------------------- |
| Linux     | `$HOME/.config/composition/config.toml`              |
| macOS     | `$HOME/Library/Application Support/composition/config.toml` |
| Windows   | `%appdata%\composition\config.toml`                  |

Pass `--config PATH` to use a specific file instead.

## Top-level fields

| Field                 | Type              | Default                                         | Description                                          |
| --------------------- | ----------------- | ----------------------------------------------- | ---------------------------------------------------- |
| `respect_gitignore`   | `bool`            | `true`                                          | Honor `.gitignore` files while walking.              |
| `ignore_dotfolders`   | `bool`            | `true`                                          | Skip directories whose name starts with `.`.         |
| `ignore_dotfiles`     | `bool`            | `true`                                          | Skip files whose name starts with `.`.               |
| `follow_symlinks`     | `bool`            | `false`                                         | Follow symlinks.                                     |
| `skip_errors`         | `bool`            | `true`                                          | Silently skip unreadable entries.                    |
| `ignored_directories` | `Array<String>`   | `["node_modules", "target", "dist", "build", "__pycache__"]` | Directory names to prune entirely. |
| `ignored_files`       | `Array<String>`   | `[]`                                            | File names to skip.                                  |
| `tracked`             | `Array<Tracked>`  | the built-in catalog                            | The languages to analyze (see below).                |

## `tracked` entries

Each `[[tracked]]` entry describes one language and how to classify its lines.

| Field        | Type              | Default     | Description                                          |
| ------------ | ----------------- | ----------- | ---------------------------------------------------- |
| `display`    | `String`          | *required*  | Unique label (for example `"Rust"`).                 |
| `extensions` | `Array<String>`   | `[]`        | File extensions, case-insensitive, leading dot optional. |
| `filenames`  | `Array<String>`   | `[]`        | Filename globs (for example `"Dockerfile*"`, `"Makefile"`). |
| `shebangs`   | `Array<String>`   | `[]`        | Shebang prefixes (for example `"/usr/bin/env python"`). |
| `comments`   | `CommentSpec`     | empty       | The comment style used to bucket lines (see below).  |

A profile must have at least one of `extensions`, `filenames`, or `shebangs`.

## Comment spec

`[tracked.comments]` describes how a language writes comments and strings. All
fields are optional.

| Field         | Type               | Description                                            |
| ------------- | ------------------ | ------------------------------------------------------ |
| `line`        | `Array<String>`    | Line-comment introducers (for example `["//", "#"]`).  |
| `block`       | `Array<Block>`     | Block comments (see below).                            |
| `strings`     | `Array<String>`    | String/char literals the classifier must skip.         |
| `doc_strings` | `Array<String>`    | Docstring delimiters treated as comments (for example Python's `"""`). |

### `block`

| Field      | Type     | Default | Description                                    |
| ---------- | -------- | ------- | ---------------------------------------------- |
| `start`    | `String` | *required* | Opening delimiter (for example `"/*"`).      |
| `end`      | `String` | *required* | Closing delimiter (for example `"*/"`).      |
| `nestable` | `bool`   | `false` | Whether block comments nest (Rust's `/* /* */ */`). |

### `strings`

| Field       | Type     | Default | Description                                          |
| ----------- | -------- | ------- | ---------------------------------------------------- |
| `start`     | `String` | *required* | Opening delimiter (for example `"\""`).            |
| `end`       | `String` | *required* | Closing delimiter.                                 |
| `escapes`   | `bool`   | `false` | Whether backslash escapes are honored.               |
| `multiline` | `bool`   | `false` | Whether the string may span multiple lines.          |

## Example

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

[[tracked.comments.strings]]
start = '"'
end = '"'
escapes = true
multiline = false

[[tracked.comments.strings]]
start = "'"
end = "'"
escapes = true
multiline = false

[[tracked]]
display = "Python"
extensions = ["py", "pyi"]
shebangs = ["/usr/bin/env python"]

[tracked.comments]
line = ["#"]
doc_strings = ["\"\"\"", "'''"]
```
