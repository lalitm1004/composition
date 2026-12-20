# composition-defaults

The **curated, opinionated language catalog** for `composition`. This crate
ships the built-in list of [`LanguageProfile`]s (extensions, filenames,
shebangs, and comment specs) consumed by the `composition` CLI when no user
configuration overrides them.

It is deliberately separate from [`composition-core`](../composition-core/README.md),
which stays opinion-free and ships no defaults.

[`LanguageProfile`]: https://docs.rs/composition-core/latest/composition_core/struct.LanguageProfile.html

## The catalog

`languages()` returns 98 definitions spanning:

- **Systems / low-level** — C, C++, Rust, Zig, D, WebAssembly, LLVM IR, …
- **JVM / .NET** — Java, Kotlin, Scala, Groovy, Clojure, C#, F#, …
- **Web** — JavaScript, TypeScript, HTML, XML, CSS, Sass, Elm, …
- **Functional / logic** — Haskell, OCaml, Elixir, Erlang, Gleam, Scheme, …
- **Data / config / markup** — JSON, YAML, TOML, Nix, HCL, Markdown, CSV, …
- **Build / package** — CMake, Meson, Starlark, Makefile, Just, …
- **Shell / script** — Shell, Fish, PowerShell, Batch, Raku, …
- **Shaders / graphics** — GLSL, HLSL, WGSL, Metal, …
- …and many more.

Each profile is keyed by one or more of `extensions`, `filenames`, or `shebangs`.
The comment specs aim to be accurate: block-comment nesting, string and
character literals, raw strings, and docstrings are captured per language so
the classifier does not miscount comment markers inside strings. A few formats
(Batch, AsciiDoc, Assembly, Vim Script) have inherently irregular syntax and are
approximated; those cases are noted inline in the source.

## Example

```rust
use composition_core::LanguageProfiles;

let profiles = LanguageProfiles::new(composition_defaults::languages())?;

// Resolve a file by path, including filename globs and shebang fallbacks.
let rust = profiles.get("rs").unwrap();
assert_eq!(rust.display(), "Rust");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## License

[MIT](../../LICENSE)
