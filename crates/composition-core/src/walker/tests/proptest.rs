//! Property-based tests: random trees + options checked against an
//! independent differential oracle.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use proptest::{prelude::*, prop_oneof, sample::select};

use super::WalkOptions;
use super::fixture::collect_relative;

const DIR_NAMES: &[&str] = &[
    "src",
    "test",
    "lib",
    "bin",
    "node_modules",
    ".git",
    ".config",
    "a",
];
const FILE_NAMES: &[&str] = &[
    "main.rs",
    "lib.rs",
    "Cargo.toml",
    "readme.md",
    "notes.txt",
    "noext",
    ".env",
    ".hidden.rs",
    "Makefile",
    "Dockerfile.dev",
    "Cargo.lock",
    "a.log",
];
const EXTS: &[&str] = &["rs", "toml", "txt", "md"];
/// The filename globs the `filenames` option may use. The oracle matches these
/// exact patterns by hand so the walker's globset handling is cross-checked.
const FILENAME_PATTERNS: &[&str] = &["Makefile", "Dockerfile*", "*.lock"];
/// The fixed `.gitignore` content written when `respect_gitignore` is on.
const GITIGNORE: &str = "*.log\n";

#[derive(Debug, Clone)]
enum NodeSpec {
    Dir(String, Vec<NodeSpec>),
    File(String),
}

#[derive(Debug, Clone)]
struct Opts {
    ignore_dotfolders: bool,
    ignore_dotfiles: bool,
    respect_gitignore: bool,
    extensions: Vec<String>,
    dir_blacklist: Vec<String>,
    file_blacklist: Vec<String>,
    filenames: Vec<String>,
}

fn name_strategy(pool: &'static [&'static str]) -> impl Strategy<Value = String> {
    select(pool).prop_map(|s| s.to_string())
}

fn tree_strategy(depth: u32) -> BoxedStrategy<NodeSpec> {
    let leaf = name_strategy(FILE_NAMES).prop_map(NodeSpec::File);
    if depth == 0 {
        return leaf.boxed();
    }

    let children = prop::collection::vec(tree_strategy(depth - 1), 0..3);
    let dir =
        (name_strategy(DIR_NAMES), children).prop_map(|(name, kids)| NodeSpec::Dir(name, kids));
    prop_oneof![leaf, dir].boxed()
}

fn opts_strategy() -> impl Strategy<Value = Opts> {
    let extensions = prop::collection::vec(name_strategy(EXTS), 0..4)
        .prop_map(|v| v.into_iter().collect::<BTreeSet<_>>().into_iter().collect());
    let dir_blacklist = prop::collection::vec(name_strategy(DIR_NAMES), 0..4);
    let file_blacklist = prop::collection::vec(name_strategy(FILE_NAMES), 0..4);
    let filenames = prop::collection::vec(name_strategy(FILENAME_PATTERNS), 0..3);

    (
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        extensions,
        dir_blacklist,
        file_blacklist,
        filenames,
    )
        .prop_map(
            |(
                ignore_dotfolders,
                ignore_dotfiles,
                respect_gitignore,
                extensions,
                dir_blacklist,
                file_blacklist,
                filenames,
            )| Opts {
                ignore_dotfolders,
                ignore_dotfiles,
                respect_gitignore,
                extensions,
                dir_blacklist,
                file_blacklist,
                filenames,
            },
        )
}

fn flatten(node: &NodeSpec, prefix: &mut Vec<String>, out: &mut BTreeSet<Vec<String>>) {
    match node {
        NodeSpec::File(name) => {
            prefix.push(name.clone());
            out.insert(prefix.clone());
            prefix.pop();
        }
        NodeSpec::Dir(name, children) => {
            prefix.push(name.clone());
            for child in children {
                flatten(child, prefix, out);
            }
            prefix.pop();
        }
    }
}

fn materialize(root: &Path, files: &BTreeSet<Vec<String>>, opts: &Opts) {
    for path in files {
        let full = root.join(path.join("/"));
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("failed to create dir");
        }
        fs::write(full, "").expect("failed to write file");
    }
    if opts.respect_gitignore {
        fs::write(root.join(".gitignore"), GITIGNORE).expect("failed to write .gitignore");
    }
}

/// Hand-rolled matcher for the exact patterns in [`FILENAME_PATTERNS`].
fn filename_matches(name: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|p| match p.as_str() {
        "Makefile" => name == "Makefile",
        "Dockerfile*" => name.starts_with("Dockerfile"),
        "*.lock" => name.ends_with(".lock"),
        _ => false,
    })
}

fn oracle(files: &BTreeSet<Vec<String>>, opts: &Opts) -> Vec<PathBuf> {
    let mut out = Vec::new();

    // The materialized root `.gitignore` is itself a file the walker yields
    // (unless it is filtered out like any other dotfile).
    let mut all: Vec<Vec<String>> = files.iter().cloned().collect();
    if opts.respect_gitignore {
        all.push(vec![".gitignore".to_string()]);
    }

    for path in all {
        let (dirs, name) = path.split_at(path.len() - 1);
        let name = &name[0];

        // Directory pruning (dotfolders, blacklist).
        let mut skip = false;
        for seg in dirs {
            if opts.dir_blacklist.contains(seg) || (opts.ignore_dotfolders && seg.starts_with('.'))
            {
                skip = true;
                break;
            }
        }
        if skip {
            continue;
        }

        // File filtering (blacklist, dotfiles).
        if opts.file_blacklist.contains(name) || (opts.ignore_dotfiles && name.starts_with('.')) {
            continue;
        }

        // Fixed `.gitignore` rule: `*.log` is ignored at any depth.
        if opts.respect_gitignore && name.ends_with(".log") {
            continue;
        }

        // Extension / filename allow-list (an OR, matching `has_allowed`).
        let allow_ext = !opts.extensions.is_empty()
            && Path::new(name)
                .extension()
                .map(|e| {
                    opts.extensions
                        .contains(&e.to_string_lossy().to_lowercase())
                })
                .unwrap_or(false);
        let allow_name = !opts.filenames.is_empty() && filename_matches(name, &opts.filenames);
        let allowed = if opts.extensions.is_empty() && opts.filenames.is_empty() {
            true
        } else {
            allow_ext || allow_name
        };
        if !allowed {
            continue;
        }

        out.push(PathBuf::from(path.join("/")));
    }

    out.sort();
    out
}

fn build_walk_options(opts: &Opts) -> WalkOptions {
    let mut options = WalkOptions::new()
        .respect_gitignore(opts.respect_gitignore)
        .follow_symlinks(false)
        .skip_errors(false)
        .ignore_dotfolders(opts.ignore_dotfolders)
        .ignore_dotfiles(opts.ignore_dotfiles);

    if !opts.extensions.is_empty() {
        options = options.extensions(opts.extensions.iter().map(String::as_str));
    }
    if !opts.filenames.is_empty() {
        options = options.filenames(opts.filenames.iter().map(String::as_str));
    }
    if !opts.dir_blacklist.is_empty() {
        options = options.blacklist_dirs(opts.dir_blacklist.iter().map(String::as_str));
    }
    if !opts.file_blacklist.is_empty() {
        options = options.blacklist_files(opts.file_blacklist.iter().map(String::as_str));
    }

    options
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn walk_matches_oracle(root in tree_strategy(2), opts in opts_strategy()) {
        let mut files = BTreeSet::new();
        flatten(&root, &mut Vec::new(), &mut files);

        let dir = tempfile::tempdir().expect("failed to create tempdir");
        materialize(dir.path(), &files, &opts);

        let got = collect_relative(dir.path(), build_walk_options(&opts));
        let expected = oracle(&files, &opts);

        prop_assert_eq!(got, expected);
    }
}
