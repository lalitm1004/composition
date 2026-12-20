//! Test fixtures: declarative tree building and result normalization.

use std::{
    fs,
    path::{Path, PathBuf},
};

use tempfile::TempDir;

use crate::walker::{WalkOptions, Walker};

/// A node in a declarative fixture tree.
pub enum Node {
    /// A directory containing child nodes.
    Dir(&'static str, Vec<Node>),
    /// A file with the given contents.
    File(&'static str, &'static str),
}

/// Materialize a fixture tree into a fresh temporary directory.
pub fn build(nodes: &[Node]) -> TempDir {
    let dir = tempfile::tempdir().expect("failed to create tempdir");
    let root = dir.path().to_path_buf();
    for node in nodes {
        materialize(&root, node);
    }
    dir
}

fn materialize(base: &Path, node: &Node) {
    match node {
        Node::Dir(name, children) => {
            let path = base.join(name);
            fs::create_dir_all(&path).expect("failed to create fixture dir");
            for child in children {
                materialize(&path, child);
            }
        }
        Node::File(name, contents) => {
            let path = base.join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("failed to create fixture parent");
            }
            fs::write(&path, contents).expect("failed to write fixture file");
        }
    }
}

/// Walk `root` with `options`, returning sorted paths relative to `root`.
pub fn collect_relative(root: &Path, options: WalkOptions) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Walker::new(root, options)
        .expect("walk should start")
        .collect()
        .expect("walk should succeed")
        .into_iter()
        .map(|path| {
            path.strip_prefix(root)
                .expect("results should stay under root")
                .to_path_buf()
        })
        .collect();
    out.sort();
    out
}

/// Create a symlink at `link` pointing to `target` (both relative to `root`).
#[cfg(unix)]
pub fn symlink(root: &Path, link: &str, target: &str) {
    let link = root.join(link);
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent).expect("failed to create symlink parent");
    }
    std::os::unix::fs::symlink(root.join(target), &link).expect("failed to create symlink");
}

/// Make a directory unreadable (and unwritable) so descending into it errors.
#[cfg(unix)]
pub fn make_unreadable_dir(root: &Path, path: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = root.join(path);
    let mut perms = fs::metadata(&path).expect("failed to stat").permissions();
    perms.set_mode(0o000);
    fs::set_permissions(&path, perms).expect("failed to chmod");
}

/// Whether a directory can actually be read (false when running as root, which
/// bypasses permission checks and would make `make_unreadable_dir` a no-op).
#[cfg(unix)]
pub fn dir_is_readable(path: &Path) -> bool {
    fs::read_dir(path).is_ok()
}
