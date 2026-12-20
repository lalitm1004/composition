//! Curated, opinionated language definitions for [`composition_core`].
//!
//! This crate ships the built-in catalog of [`LanguageProfile`]s (extensions,
//! filenames, shebangs, and comment specs) consumed by the `composition` CLI
//! when no user configuration overrides them. It is deliberately separate from
//! [`composition_core`], which stays opinion-free and ships no defaults.
//!
//! The comment specs aim to be accurate: block-comment nesting, string and
//! character literals, raw strings, and docstrings are captured per language so
//! the classifier does not miscount comment markers inside strings. A few
//! formats (batch files, AsciiDoc, assembly) have inherently irregular comment
//! syntax and are approximated; those cases are noted inline.

use composition_core::{BlockComment, CommentSpec, LanguageProfile, StringSpec};

/// The built-in catalog of language definitions.
///
/// Every entry is validated for ambiguity (duplicate extensions, filenames, or
/// shebangs) when compiled into a [`LanguageProfiles`](composition_core::LanguageProfiles).
pub fn languages() -> Vec<LanguageProfile> {
    vec![
        // Systems / low-level.
        assembly(),
        c(),
        cpp(),
        d(),
        zig(),
        rust(),
        webassembly(),
        llvm(),
        // Hardware description.
        vhdl(),
        verilog(),
        // Scientific / numeric.
        fortran(),
        matlab(),
        r(),
        julia(),
        ada(),
        // JVM / .NET.
        java(),
        kotlin(),
        scala(),
        groovy(),
        clojure(),
        csharp(),
        fsharp(),
        visual_basic(),
        // Web.
        javascript(),
        typescript(),
        coffeescript(),
        html(),
        xml(),
        css(),
        sass(),
        qml(),
        elm(),
        purescript(),
        haxe(),
        reasonml(),
        solidity(),
        // Functional / logic.
        haskell(),
        ocaml(),
        elixir(),
        erlang(),
        gleam(),
        roc(),
        pony(),
        scheme(),
        lisp(),
        forth(),
        factor(),
        dhall(),
        nim(),
        crystal(),
        vala(),
        actionscript(),
        // Data / config / markup.
        json(),
        json5(),
        jsonc(),
        yaml(),
        toml(),
        ini(),
        nix(),
        hcl(),
        protobuf(),
        thrift(),
        graphviz(),
        tex(),
        markdown(),
        asciidoc(),
        csv(),
        // Build / package.
        cmake(),
        meson(),
        starlark(),
        makefile(),
        just(),
        // Shell / script.
        shell(),
        fish(),
        powershell(),
        batch(),
        raku(),
        // Shaders / graphics.
        glsl(),
        hlsl(),
        wgsl(),
        metal(),
        openscad(),
        // Configuration / service / infrastructure.
        systemd(),
        desktop(),
        git(),
        puppet(),
        pascal(),
        vim(),
        python(),
        go(),
        swift(),
        dart(),
        ruby(),
        perl(),
        php(),
        lua(),
        sql(),
        dockerfile(),
    ]
}

// --- Systems / low-level -------------------------------------------------

fn assembly() -> LanguageProfile {
    // Comment syntax varies by assembler (`;` for NASM, `#` for GAS); both are
    // accepted as an approximation.
    profile(
        "Assembly",
        &["asm", "s"],
        spec(&[";", "#"], vec![], vec![dq(), sq()], &[]),
    )
}

fn c() -> LanguageProfile {
    profile("C", &["c", "h"], c_style())
}

fn cpp() -> LanguageProfile {
    profile(
        "C++",
        &["cpp", "cc", "cxx", "hpp", "hh", "hxx", "inl"],
        c_style(),
    )
}

fn d() -> LanguageProfile {
    profile(
        "D",
        &["d", "di"],
        spec(
            &["//"],
            vec![block("/*", "*/", false), block("/+", "+/", true)],
            vec![dq(), sq(), backtick()],
            &[],
        ),
    )
}

fn zig() -> LanguageProfile {
    profile("Zig", &["zig"], spec(&["//"], vec![], vec![dq()], &[]))
}

fn rust() -> LanguageProfile {
    profile(
        "Rust",
        &["rs"],
        spec(
            &["//"],
            vec![block("/*", "*/", true)],
            vec![dq(), sq(), raw("r\"", "\""), raw("r#\"", "\"#")],
            &[],
        ),
    )
}

fn webassembly() -> LanguageProfile {
    profile(
        "WebAssembly",
        &["wat"],
        spec(&[";;"], vec![block("(;", ";)", true)], vec![dq()], &[]),
    )
}

fn llvm() -> LanguageProfile {
    profile("LLVM IR", &["ll"], spec(&[";"], vec![], vec![dq()], &[]))
}

// --- Hardware description -------------------------------------------------

fn vhdl() -> LanguageProfile {
    profile(
        "VHDL",
        &["vhd", "vhdl"],
        spec(&["--"], vec![], vec![dq()], &[]),
    )
}

fn verilog() -> LanguageProfile {
    profile("Verilog", &["v", "sv", "svh"], c_style())
}

// --- Scientific / numeric -------------------------------------------------

fn fortran() -> LanguageProfile {
    // `!` handles free-form comments; fixed-form column-1 comments are not modeled.
    profile(
        "Fortran",
        &["f", "f90", "f95", "f03", "f08", "for"],
        spec(&["!"], vec![], vec![sq(), dq()], &[]),
    )
}

fn matlab() -> LanguageProfile {
    profile(
        "MATLAB",
        &["m", "matlab"],
        spec(&["%"], vec![block("%{", "%}", false)], vec![sq()], &[]),
    )
}

fn r() -> LanguageProfile {
    shebang(
        "R",
        &["r"],
        &["/usr/bin/env Rscript", "/usr/bin/Rscript"],
        spec(&["#"], vec![], vec![dq(), sq()], &[]),
    )
}

fn julia() -> LanguageProfile {
    profile(
        "Julia",
        &["jl"],
        spec(
            &["#"],
            vec![block("#=", "=#", true)],
            vec![dq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn ada() -> LanguageProfile {
    profile(
        "Ada",
        &["adb", "ads", "ada"],
        spec(&["--"], vec![], vec![dq()], &[]),
    )
}

// --- JVM / .NET ------------------------------------------------------------

fn java() -> LanguageProfile {
    profile(
        "Java",
        &["java"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn kotlin() -> LanguageProfile {
    profile("Kotlin", &["kt", "kts"], c_style_nested_with_triple())
}

fn scala() -> LanguageProfile {
    profile("Scala", &["scala", "sc"], c_style_nested_with_triple())
}

fn groovy() -> LanguageProfile {
    profile(
        "Groovy",
        &["groovy", "gradle", "gvy", "gy"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn clojure() -> LanguageProfile {
    profile(
        "Clojure",
        &["clj", "cljs", "cljc", "edn"],
        spec(&[";"], vec![], vec![dq()], &[]),
    )
}

fn csharp() -> LanguageProfile {
    profile(
        "C#",
        &["cs", "csx", "cake"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![
                dq(),
                sq(),
                raw("$\"", "\""),
                StringSpec {
                    start: "@\"".into(),
                    end: "\"".into(),
                    escapes: false,
                    multiline: true,
                },
            ],
            &[],
        ),
    )
}

fn fsharp() -> LanguageProfile {
    profile(
        "F#",
        &["fs", "fsi", "fsx", "fsscript"],
        spec(
            &["//"],
            vec![block("(*", "*)", true)],
            vec![dq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn visual_basic() -> LanguageProfile {
    profile(
        "Visual Basic",
        &["vb", "vbs", "bas", "frm"],
        spec(&["'"], vec![], vec![dq()], &[]),
    )
}

// --- Web --------------------------------------------------------------------

fn javascript() -> LanguageProfile {
    shebang(
        "JavaScript",
        &["js", "jsx", "mjs", "cjs"],
        &["/usr/bin/env node", "/usr/bin/node"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq(), backtick()],
            &[],
        ),
    )
}

fn typescript() -> LanguageProfile {
    profile(
        "TypeScript",
        &["ts", "tsx", "mts", "cts"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq(), backtick()],
            &[],
        ),
    )
}

fn coffeescript() -> LanguageProfile {
    profile(
        "CoffeeScript",
        &["coffee", "litcoffee"],
        spec(
            &["#"],
            vec![block("###", "###", false)],
            vec![dq(), sq(), triple("\"\"\""), triple("'''")],
            &[],
        ),
    )
}

fn html() -> LanguageProfile {
    profile("HTML", &["html", "htm", "xhtml", "shtml"], markup())
}

fn xml() -> LanguageProfile {
    profile(
        "XML",
        &[
            "xml", "svg", "xsd", "xsl", "xslt", "wsdl", "xaml", "plist", "rss", "atom",
        ],
        markup(),
    )
}

fn css() -> LanguageProfile {
    profile(
        "CSS",
        &["css"],
        spec(&[], vec![block("/*", "*/", false)], vec![dq(), sq()], &[]),
    )
}

fn sass() -> LanguageProfile {
    profile(
        "Sass",
        &["scss", "sass", "less"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq()],
            &[],
        ),
    )
}

fn qml() -> LanguageProfile {
    profile("QML", &["qml"], c_style())
}

fn elm() -> LanguageProfile {
    profile(
        "Elm",
        &["elm"],
        spec(
            &["--"],
            vec![block("{-", "-}", true)],
            vec![dq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn purescript() -> LanguageProfile {
    profile(
        "PureScript",
        &["purs"],
        spec(
            &["--"],
            vec![block("{-", "-}", true)],
            vec![dq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn haxe() -> LanguageProfile {
    profile("Haxe", &["hx"], c_style())
}

fn reasonml() -> LanguageProfile {
    profile(
        "ReasonML",
        &["re", "rei"],
        spec(&["//"], vec![block("/*", "*/", false)], vec![dq()], &[]),
    )
}

fn solidity() -> LanguageProfile {
    profile("Solidity", &["sol"], c_style())
}

// --- Functional / logic -----------------------------------------------------

fn haskell() -> LanguageProfile {
    profile(
        "Haskell",
        &["hs", "lhs"],
        spec(&["--"], vec![block("{-", "-}", true)], vec![dq()], &[]),
    )
}

fn ocaml() -> LanguageProfile {
    profile(
        "OCaml",
        &["ml", "mli"],
        spec(&[], vec![block("(*", "*)", true)], vec![dq()], &[]),
    )
}

fn elixir() -> LanguageProfile {
    profile(
        "Elixir",
        &["ex", "exs"],
        spec(&["#"], vec![], vec![dq(), triple("\"\"\"")], &[]),
    )
}

fn erlang() -> LanguageProfile {
    profile(
        "Erlang",
        &["erl", "hrl"],
        spec(&["%"], vec![], vec![dq()], &[]),
    )
}

fn gleam() -> LanguageProfile {
    profile("Gleam", &["gleam"], spec(&["//"], vec![], vec![dq()], &[]))
}

fn roc() -> LanguageProfile {
    profile("Roc", &["roc"], spec(&["#"], vec![], vec![dq()], &[]))
}

fn pony() -> LanguageProfile {
    profile(
        "Pony",
        &["pony"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn scheme() -> LanguageProfile {
    profile(
        "Scheme",
        &["rkt", "scm", "ss", "sch", "sld"],
        spec(&[";"], vec![block("#|", "|#", true)], vec![dq()], &[]),
    )
}

fn lisp() -> LanguageProfile {
    profile(
        "Lisp",
        &["lisp", "lsp", "el", "cl"],
        spec(&[";"], vec![block("#|", "|#", true)], vec![dq()], &[]),
    )
}

fn forth() -> LanguageProfile {
    profile(
        "Forth",
        &["forth", "fth", "4th"],
        spec(&["\\"], vec![block("(", ")", false)], vec![dq()], &[]),
    )
}

fn factor() -> LanguageProfile {
    profile(
        "Factor",
        &["factor"],
        spec(&["!"], vec![block("(", ")", true)], vec![dq()], &[]),
    )
}

fn dhall() -> LanguageProfile {
    profile(
        "Dhall",
        &["dhall"],
        spec(&["--"], vec![block("{-", "-}", true)], vec![dq()], &[]),
    )
}

fn nim() -> LanguageProfile {
    profile(
        "Nim",
        &["nim", "nims"],
        spec(
            &["#"],
            vec![block("#[", "]#", true)],
            vec![dq(), triple("\"\"\"")],
            &[],
        ),
    )
}

fn crystal() -> LanguageProfile {
    profile("Crystal", &["cr"], spec(&["#"], vec![], vec![dq()], &[]))
}

fn vala() -> LanguageProfile {
    profile("Vala", &["vala", "vapi"], c_style())
}

fn actionscript() -> LanguageProfile {
    profile("ActionScript", &["as"], c_style())
}

// --- Data / config / markup -------------------------------------------------

fn json() -> LanguageProfile {
    profile(
        "JSON",
        &["json", "jsonl", "ndjson", "geojson", "har"],
        spec(&[], vec![], vec![dq()], &[]),
    )
}

fn json5() -> LanguageProfile {
    profile(
        "JSON5",
        &["json5"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq()],
            &[],
        ),
    )
}

fn jsonc() -> LanguageProfile {
    profile(
        "JSONC",
        &["jsonc"],
        spec(&["//"], vec![block("/*", "*/", false)], vec![dq()], &[]),
    )
}

fn yaml() -> LanguageProfile {
    profile(
        "YAML",
        &["yml", "yaml"],
        spec(&["#"], vec![], vec![dq(), sq()], &[]),
    )
}

fn toml() -> LanguageProfile {
    profile(
        "TOML",
        &["toml"],
        spec(
            &["#"],
            vec![],
            vec![dq(), sq(), triple("\"\"\""), triple("'''")],
            &[],
        ),
    )
}

fn ini() -> LanguageProfile {
    profile(
        "INI",
        &["ini", "cfg", "conf", "properties"],
        spec(&["#", ";"], vec![], vec![dq(), sq()], &[]),
    )
}

fn nix() -> LanguageProfile {
    // `''...''` is the literal (non-escaping, multiline) string form.
    profile(
        "Nix",
        &["nix"],
        spec(
            &["#"],
            vec![block("/*", "*/", true)],
            vec![dq(), plain("''", "''")],
            &[],
        ),
    )
}

fn hcl() -> LanguageProfile {
    profile(
        "HCL",
        &["tf", "hcl", "tfvars"],
        spec(
            &["#", "//"],
            vec![block("/*", "*/", false)],
            vec![dq()],
            &[],
        ),
    )
}

fn protobuf() -> LanguageProfile {
    profile("Protocol Buffers", &["proto"], c_style())
}

fn thrift() -> LanguageProfile {
    profile(
        "Thrift",
        &["thrift"],
        spec(
            &["#", "//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq()],
            &[],
        ),
    )
}

fn graphviz() -> LanguageProfile {
    profile("Graphviz", &["dot", "gv"], c_style())
}

fn tex() -> LanguageProfile {
    profile(
        "TeX",
        &["tex", "sty", "cls", "bib"],
        spec(&["%"], vec![], vec![], &[]),
    )
}

fn markdown() -> LanguageProfile {
    profile(
        "Markdown",
        &["md", "markdown", "mdx", "mkd", "mdown", "rmd", "qmd"],
        spec(&[], vec![block("<!--", "-->", false)], vec![], &[]),
    )
}

fn asciidoc() -> LanguageProfile {
    // Approximate: `//` is only a comment at the start of a line in AsciiDoc.
    profile(
        "AsciiDoc",
        &["adoc", "asciidoc"],
        spec(&["//"], vec![block("////", "////", false)], vec![], &[]),
    )
}

fn csv() -> LanguageProfile {
    profile("CSV", &["csv"], spec(&[], vec![], vec![dq()], &[]))
}

// --- Build / package ---------------------------------------------------------

fn cmake() -> LanguageProfile {
    profile("CMake", &["cmake"], spec(&["#"], vec![], vec![dq()], &[]))
        .with_filenames(&["CMakeLists.txt"])
}

fn meson() -> LanguageProfile {
    profile(
        "Meson",
        &["meson"],
        spec(&["#"], vec![], vec![dq(), sq()], &[]),
    )
    .with_filenames(&["meson.build", "meson_options.txt"])
}

fn starlark() -> LanguageProfile {
    profile(
        "Starlark",
        &["bzl", "star"],
        spec(
            &["#"],
            vec![],
            vec![dq(), sq(), triple("\"\"\""), triple("'''")],
            &[],
        ),
    )
    .with_filenames(&["BUILD", "BUILD.bazel", "WORKSPACE", "MODULE.bazel"])
}

fn makefile() -> LanguageProfile {
    profile(
        "Makefile",
        &["mk", "make", "mak"],
        spec(&["#"], vec![], vec![], &[]),
    )
    .with_filenames(&["Makefile", "makefile", "GNUmakefile"])
}

fn just() -> LanguageProfile {
    profile("Just", &[], spec(&["#"], vec![], vec![], &[]))
        .with_filenames(&["Justfile", "justfile"])
}

// --- Shell / script -----------------------------------------------------------

fn shell() -> LanguageProfile {
    shebang(
        "Shell",
        &["sh", "bash", "zsh", "ksh", "csh", "tcsh", "dash"],
        &[
            "/bin/sh",
            "/bin/bash",
            "/bin/zsh",
            "/bin/ksh",
            "/bin/csh",
            "/usr/bin/env bash",
            "/usr/bin/env sh",
            "/usr/bin/env zsh",
        ],
        spec(&["#"], vec![], vec![dq(), plain("'", "'")], &[]),
    )
    .with_filenames(&[
        ".bashrc",
        ".bash_profile",
        ".zshrc",
        ".zprofile",
        ".profile",
    ])
}

fn fish() -> LanguageProfile {
    shebang(
        "Fish",
        &["fish"],
        &["/usr/bin/env fish", "/bin/fish"],
        spec(&["#"], vec![], vec![dq(), plain("'", "'")], &[]),
    )
}

fn powershell() -> LanguageProfile {
    profile(
        "PowerShell",
        &["ps1", "psm1", "psd1"],
        spec(
            &["#"],
            vec![block("<#", "#>", false)],
            vec![dq(), sq()],
            &[],
        ),
    )
}

fn batch() -> LanguageProfile {
    // Approximate: `::` is a label hack and `REM` is the official comment.
    profile(
        "Batch",
        &["bat", "cmd"],
        spec(&["::", "REM"], vec![], vec![plain("\"", "\"")], &[]),
    )
}

fn raku() -> LanguageProfile {
    shebang(
        "Raku",
        &["raku", "rakumod", "p6", "pl6"],
        &["/usr/bin/env raku", "/usr/bin/raku"],
        spec(&["#"], vec![block("#`(", ")", true)], vec![dq(), sq()], &[]),
    )
}

// --- Shaders / graphics --------------------------------------------------------

fn glsl() -> LanguageProfile {
    profile("GLSL", &["glsl", "vert", "frag", "geom", "comp"], c_style())
}

fn hlsl() -> LanguageProfile {
    profile("HLSL", &["hlsl", "fx", "cg"], c_style())
}

fn wgsl() -> LanguageProfile {
    profile("WGSL", &["wgsl"], c_style())
}

fn metal() -> LanguageProfile {
    profile("Metal", &["metal"], c_style())
}

fn openscad() -> LanguageProfile {
    profile("OpenSCAD", &["scad"], c_style())
}

// --- Configuration / service / infrastructure ----------------------------------

fn systemd() -> LanguageProfile {
    profile(
        "systemd",
        &["service", "timer", "socket", "mount", "target"],
        spec(&["#", ";"], vec![], vec![dq(), sq()], &[]),
    )
}

fn desktop() -> LanguageProfile {
    profile(
        "Desktop Entry",
        &["desktop"],
        spec(&["#"], vec![], vec![dq()], &[]),
    )
}

fn git() -> LanguageProfile {
    profile("Git", &[], spec(&["#", ";"], vec![], vec![], &[])).with_filenames(&[
        ".gitignore",
        ".gitconfig",
        ".gitmodules",
    ])
}

fn puppet() -> LanguageProfile {
    profile(
        "Puppet",
        &["pp"],
        spec(
            &["#", "//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq()],
            &[],
        ),
    )
}

fn pascal() -> LanguageProfile {
    profile(
        "Pascal",
        &["pas", "dpr", "dpk", "lpr"],
        spec(
            &["//"],
            vec![block("{", "}", false), block("(*", "*)", true)],
            vec![sq()],
            &[],
        ),
    )
}

fn vim() -> LanguageProfile {
    // Approximate: `"` introduces a comment, single-quoted strings are literal.
    profile(
        "Vim Script",
        &["vim"],
        spec(&["\""], vec![], vec![plain("'", "'")], &[]),
    )
    .with_filenames(&[".vimrc", "vimrc"])
}

// --- General-purpose (continued) -------------------------------------------------

fn python() -> LanguageProfile {
    shebang(
        "Python",
        &["py", "pyi", "pyw", "pyx", "pxd", "pxi"],
        &[
            "/usr/bin/env python",
            "/usr/bin/python",
            "/usr/local/bin/python",
            "/bin/python",
        ],
        spec(&["#"], vec![], vec![dq(), sq()], &["\"\"\"", "'''"]),
    )
}

fn go() -> LanguageProfile {
    profile(
        "Go",
        &["go"],
        spec(
            &["//"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq(), backtick()],
            &[],
        ),
    )
}

fn swift() -> LanguageProfile {
    profile("Swift", &["swift"], c_style_nested_with_triple())
}

fn dart() -> LanguageProfile {
    profile(
        "Dart",
        &["dart"],
        spec(
            &["//"],
            vec![block("/*", "*/", true)],
            vec![dq(), sq(), triple("\"\"\""), triple("'''")],
            &[],
        ),
    )
}

fn ruby() -> LanguageProfile {
    shebang(
        "Ruby",
        &["rb", "erb", "gemspec", "rake"],
        &["/usr/bin/env ruby", "/usr/bin/ruby"],
        spec(
            &["#"],
            vec![block("=begin", "=end", false)],
            vec![dq(), sq(), backtick()],
            &[],
        ),
    )
    .with_filenames(&[
        "Rakefile",
        "Gemfile",
        "Podfile",
        "Vagrantfile",
        "Guardfile",
        "Capfile",
        "Brewfile",
    ])
}

fn perl() -> LanguageProfile {
    shebang(
        "Perl",
        &["pl", "pm"],
        &["/usr/bin/env perl", "/usr/bin/perl"],
        spec(&["#"], vec![], vec![dq(), sq()], &[]),
    )
}

fn php() -> LanguageProfile {
    profile(
        "PHP",
        &["php", "phtml"],
        spec(
            &["//", "#"],
            vec![block("/*", "*/", false)],
            vec![dq(), sq()],
            &[],
        ),
    )
}

fn lua() -> LanguageProfile {
    profile(
        "Lua",
        &["lua"],
        spec(
            &["--"],
            vec![block("--[[", "]]", false)],
            vec![dq(), sq(), raw("[[", "]]")],
            &[],
        ),
    )
}

fn sql() -> LanguageProfile {
    profile(
        "SQL",
        &["sql"],
        spec(
            &["--"],
            vec![block("/*", "*/", false)],
            vec![sq(), dq()],
            &[],
        ),
    )
}

fn dockerfile() -> LanguageProfile {
    profile("Dockerfile", &[], spec(&["#"], vec![], vec![], &[]))
        .with_filenames(&["Dockerfile*", "Containerfile"])
}

// --- constructors ---------------------------------------------------------

fn profile(display: &str, extensions: &[&str], comments: CommentSpec) -> LanguageProfile {
    LanguageProfile {
        display: display.into(),
        extensions: extensions.iter().map(|s| s.to_string()).collect(),
        filenames: Vec::new(),
        shebangs: Vec::new(),
        comments,
    }
}

fn shebang(
    display: &str,
    extensions: &[&str],
    shebangs: &[&str],
    comments: CommentSpec,
) -> LanguageProfile {
    let mut profile = profile(display, extensions, comments);
    profile.shebangs = shebangs.iter().map(|s| s.to_string()).collect();
    profile
}

trait WithFilenames {
    fn with_filenames(self, filenames: &[&str]) -> Self;
}

impl WithFilenames for LanguageProfile {
    fn with_filenames(mut self, filenames: &[&str]) -> Self {
        self.filenames = filenames.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// Build a [`CommentSpec`] from line comments, block comments, strings, and
/// docstring delimiters.
fn spec(
    line: &[&str],
    block: Vec<BlockComment>,
    strings: Vec<StringSpec>,
    doc_strings: &[&str],
) -> CommentSpec {
    CommentSpec {
        line: line.iter().map(|s| s.to_string()).collect(),
        block,
        strings,
        doc_strings: doc_strings.iter().map(|s| s.to_string()).collect(),
    }
}

/// A C-family comment style: `//` line, non-nesting `/* */` block, and
/// double/single-quoted literals.
fn c_style() -> CommentSpec {
    spec(
        &["//"],
        vec![block("/*", "*/", false)],
        vec![dq(), sq()],
        &[],
    )
}

/// A C-family style with *nested* block comments (Rust, Swift, Kotlin, Scala).
fn c_style_nested_with_triple() -> CommentSpec {
    spec(
        &["//"],
        vec![block("/*", "*/", true)],
        vec![dq(), triple("\"\"\"")],
        &[],
    )
}

/// An HTML/XML comment style: `<!-- -->` block only.
fn markup() -> CommentSpec {
    spec(
        &[],
        vec![block("<!--", "-->", false)],
        vec![dq(), sq()],
        &[],
    )
}

fn block(start: &str, end: &str, nestable: bool) -> BlockComment {
    BlockComment {
        start: start.into(),
        end: end.into(),
        nestable,
    }
}

/// A double-quoted string with backslash escapes.
fn dq() -> StringSpec {
    StringSpec {
        start: "\"".into(),
        end: "\"".into(),
        escapes: true,
        multiline: false,
    }
}

/// A single-quoted string with backslash escapes.
fn sq() -> StringSpec {
    StringSpec {
        start: "'".into(),
        end: "'".into(),
        escapes: true,
        multiline: false,
    }
}

/// A backtick template literal with escapes, spanning multiple lines.
fn backtick() -> StringSpec {
    StringSpec {
        start: "`".into(),
        end: "`".into(),
        escapes: true,
        multiline: true,
    }
}

/// A triple-quoted string that spans multiple lines.
fn triple(delim: &str) -> StringSpec {
    StringSpec {
        start: delim.into(),
        end: delim.into(),
        escapes: true,
        multiline: true,
    }
}

/// A raw (non-escaping) string with an explicit end delimiter.
fn raw(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: false,
    }
}

/// A plain (non-escaping) single-line string.
fn plain(start: &str, end: &str) -> StringSpec {
    StringSpec {
        start: start.into(),
        end: end.into(),
        escapes: false,
        multiline: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::LanguageProfiles;

    #[test]
    fn catalog_is_comprehensive() {
        assert!(languages().len() >= 90);
    }

    #[test]
    fn catalog_compiles_without_ambiguity() {
        // Duplicate extensions, filenames, or shebangs would fail validation.
        let profiles = LanguageProfiles::new(languages()).unwrap();
        assert_eq!(profiles.len(), languages().len());
    }

    #[test]
    fn every_profile_has_a_display_and_matches() {
        for profile in languages() {
            assert!(!profile.display.is_empty());
            assert!(
                !profile.extensions.is_empty()
                    || !profile.filenames.is_empty()
                    || !profile.shebangs.is_empty()
            );
        }
    }

    #[test]
    fn rust_spec_is_accurate() {
        let profiles = LanguageProfiles::new(languages()).unwrap();
        let rust = profiles.get("rs").unwrap();
        assert_eq!(rust.display(), "Rust");
        // Nested block comment: `/* /* */ */` is one comment line.
        let counts = rust.comment().classify(b"/* /* */ */\n");
        assert_eq!(counts.comment, 1);
        assert_eq!(counts.code, 0);
    }

    #[test]
    fn rust_doc_comments_are_comments() {
        let profiles = LanguageProfiles::new(languages()).unwrap();
        let spec = profiles.get("rs").unwrap().comment();

        // `//` is a prefix of `///` and `//!`, and `/*` is a prefix of `/**`
        // and `/*!`, so all four doc-comment forms are classified as comments.
        let counts =
            spec.classify(b"/// outer doc\n//! inner doc\n/** block doc */\n/*! inner block */\n");
        assert_eq!(counts.comment, 4);
        assert_eq!(counts.code, 0);
    }

    #[test]
    fn dockerfile_matches_by_filename() {
        let profiles = LanguageProfiles::new(languages()).unwrap();
        let docker = profiles
            .resolve(std::path::Path::new("Dockerfile.dev"))
            .unwrap();
        assert_eq!(docker.display(), "Dockerfile");
    }
}
