# composition-core

The **opinion-free engine** behind `composition`. This crate walks a directory
tree, classifies every physical line into one of three buckets, and aggregates
the results per language.

It deliberately ships **no defaults, no built-in language catalog, and no
configuration loading**. Every filter, language profile, and comment spec is
supplied by the caller. The [`composition-defaults`](../composition-defaults/README.md)
crate ships the curated catalog, and the [`composition-cli`](../composition-cli/README.md)
crate owns configuration and rendering.

## Bucket semantics

Every physical line falls into exactly one bucket:

- **Code** — contains at least one code token. A trailing comment does not
  change this (for example `let x = 1; // note` is code).
- **Comment** — the entire non-whitespace content is a comment.
- **Blank** — empty or whitespace-only.

## Public API

| Item | Purpose |
| --- | --- |
| `analyze(path, profiles, options, threads)` | Run the end-to-end pipeline and return a `Report`. |
| `WalkOptions` | Control `.gitignore`, dotfiles/dotfolders, symlinks, and ignore lists. |
| `LanguageProfile` / `CommentSpec` | Describe a language and how to classify its lines. |
| `LanguageProfiles` | Compile and validate a set of profiles; resolve a file to a profile. |
| `Report` / `LanguageStats` / `LineCounts` / `LineKind` | The analysis result model. |

The crate is a library with no binary target.

## Example

```rust
use composition_core::{analyze, LanguageProfiles, WalkOptions};

// Build a registry from a caller-supplied set of profiles.
let profiles = LanguageProfiles::new(composition_defaults::languages())?;

let report = analyze(
    &".".into(),
    &profiles,
    WalkOptions::new(),
    None, // auto-detect thread count
)?;

for stats in &report.languages {
    println!("{}: {} code lines", stats.display, stats.counts.code);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

> This example uses `composition-defaults` for convenience; `composition-core`
> itself has no catalog and works with any profiles you build by hand.

## License

[MIT](../../LICENSE)
