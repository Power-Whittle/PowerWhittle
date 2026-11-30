//! Checks that no Rust file in the workspace's `crates/` is over 1,500 lines, so each stays
//! small enough to read whole (docs/ROADMAP.md). A file that grows past it is split by what
//! its parts do, with its tests moved as whole functions to a sibling file.

use std::path::{Path, PathBuf};

/// The most lines a Rust file may have.
const MOST_LINES: usize = 1_500;

/// Every `.rs` file under `dir`, build output and hidden folders left out.
fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        if path.is_dir() {
            if name.is_some_and(|n| n == "target" || n.starts_with('.')) {
                continue;
            }
            rust_files(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

/// Each file over `most` lines, as `path: lines`, the path from `root`.
fn too_long(root: &Path, files: &[PathBuf], most: usize) -> Vec<String> {
    files
        .iter()
        .filter_map(|file| {
            let lines = std::fs::read_to_string(file).unwrap().lines().count();
            (lines > most).then(|| {
                let shown = file.strip_prefix(root).unwrap_or(file);
                format!("{}: {lines}", shown.to_string_lossy().replace('\\', "/"))
            })
        })
        .collect()
}

#[test]
fn no_rust_file_in_crates_is_over_1500_lines() {
    let app = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = app.parent().unwrap();
    let mut files = Vec::new();
    rust_files(crates, &mut files);
    files.sort();
    assert!(
        files.len() > 100,
        "the walk found only {} files in {}",
        files.len(),
        crates.display()
    );
    let long = too_long(crates.parent().unwrap_or(crates), &files, MOST_LINES);
    assert!(
        long.is_empty(),
        "these Rust files are over {MOST_LINES} lines; split each by what its parts do:\n{}",
        long.join("\n")
    );
}

#[test]
fn a_file_over_the_limit_is_named_with_its_lines() {
    let dir = std::env::temp_dir().join(format!("cut-craft-file-lengths-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("a/src")).unwrap();
    std::fs::create_dir_all(dir.join("a/target")).unwrap();
    std::fs::write(dir.join("a/src/short.rs"), "fn a() {}\n".repeat(3)).unwrap();
    std::fs::write(dir.join("a/src/long.rs"), "fn a() {}\n".repeat(4)).unwrap();
    std::fs::write(dir.join("a/target/built.rs"), "fn a() {}\n".repeat(9)).unwrap();
    let mut files = Vec::new();
    rust_files(&dir, &mut files);
    files.sort();
    let long = too_long(&dir, &files, 3);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(long, ["a/src/long.rs: 4"]);
}
