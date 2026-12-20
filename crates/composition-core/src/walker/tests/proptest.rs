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
];
const EXTS: &[&str] = &["rs", "toml", "txt", "md"];

#[derive(Debug, Clone)]
enum NodeSpec {
    Dir(String, Vec<NodeSpec>),
    File(String),
}

#[derive(Debug, Clone)]
struct Opts {
    ignore_dotfolders: bool,
    ignore_dotfiles: bool,
    extensions: Vec<String>,
    dir_blacklist: Vec<String>,
    file_blacklist: Vec<String>,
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

    (
        any::<bool>(),
        any::<bool>(),
        extensions,
        dir_blacklist,
        file_blacklist,
    )
        .prop_map(
            |(ignore_dotfolders, ignore_dotfiles, extensions, dir_blacklist, file_blacklist)| {
                Opts {
                    ignore_dotfolders,
                    ignore_dotfiles,
                    extensions,
                    dir_blacklist,
                    file_blacklist,
                }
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

fn materialize(root: &Path, files: &BTreeSet<Vec<String>>) {
    for path in files {
        let full = root.join(path.join("/"));
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("failed to create dir");
        }
        fs::write(full, "").expect("failed to write file");
    }
}

fn oracle(files: &BTreeSet<Vec<String>>, opts: &Opts) -> Vec<PathBuf> {
    let mut out = Vec::new();

    for path in files {
        let (dirs, name) = path.split_at(path.len() - 1);
        let name = &name[0];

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

        if opts.file_blacklist.contains(name) || (opts.ignore_dotfiles && name.starts_with('.')) {
            continue;
        }

        if !opts.extensions.is_empty() {
            let matched = Path::new(name)
                .extension()
                .map(|e| {
                    opts.extensions
                        .contains(&e.to_string_lossy().to_lowercase())
                })
                .unwrap_or(false);
            if !matched {
                continue;
            }
        }

        out.push(PathBuf::from(path.join("/")));
    }

    out.sort();
    out
}

fn build_walk_options(opts: &Opts) -> WalkOptions {
    let mut options = WalkOptions::new()
        .respect_gitignore(false)
        .follow_symlinks(false)
        .skip_errors(false)
        .ignore_dotfolders(opts.ignore_dotfolders)
        .ignore_dotfiles(opts.ignore_dotfiles);

    if !opts.extensions.is_empty() {
        options = options.extensions(opts.extensions.iter().map(String::as_str));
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
        materialize(dir.path(), &files);

        let got = collect_relative(dir.path(), build_walk_options(&opts));
        let expected = oracle(&files, &opts);

        prop_assert_eq!(got, expected);
    }
}
