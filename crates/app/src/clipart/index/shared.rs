//! The index kept in each library folder's sidecar (always, now), so it goes with the folder
//! and computers sharing a network folder share it. Each computer
//! writes only its own file, `.powerwhittle-library/<computer name>.json`, and reads
//! everyone's, so no two write the same file over the network; where two disagree about a
//! file's tags, the later change wins. Paths in it are kept from the library folder, with
//! `/` between folders whatever the computer, so it reads the same on Windows, Linux and a
//! Mac, wherever the share is mounted.

use super::{Index, Known, Saved, Seen};
use crate::clipart::network;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The folder in a library folder that holds its index files; hidden, so the Library
/// doesn't list it.
pub const FOLDER: &str = ".powerwhittle-library";

/// This computer's name, as its index file is named: letters, digits, `-` and `_` only.
pub fn computer() -> String {
    let name: String = gethostname::gethostname()
        .to_string_lossy()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() {
        "computer".into()
    } else {
        name
    }
}

/// This computer's index file in library folder `root`.
pub fn own_file(root: &Path) -> PathBuf {
    root.join(FOLDER).join(format!("{}.json", computer()))
}

/// `file` (kept as [`network::kept`] keeps it) as kept in `root`'s index: from `root`, with
/// `/` between folders; `None` if it isn't in `root`.
pub fn relative(root: &Path, file: &Path) -> Option<PathBuf> {
    let rest = file.strip_prefix(network::kept(root)).ok()?;
    let parts: Vec<String> = (rest.components())
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(PathBuf::from(parts.join("/")))
}

/// `file`, kept from library folder `root` (as [`network::kept`] keeps it), as the index
/// keeps it.
pub fn absolute(root: &Path, file: &Path) -> PathBuf {
    let file = file.to_string_lossy();
    (file.split('/').filter(|p| !p.is_empty())).fold(root.to_path_buf(), |p, part| p.join(part))
}

/// An index file read from a library folder: the folder, the file, what it looked like, and
/// what was in it.
pub type Found = (PathBuf, PathBuf, Seen, Saved);

/// The index files in each of `roots` (this computer's and the others') not read yet, or
/// changed since they were (`read`). Run in the background: the folders may be on a slow
/// share.
pub fn read_changed(roots: &[PathBuf], read: &HashMap<PathBuf, Seen>) -> Vec<Found> {
    let mut found = vec![];
    for root in roots {
        let Ok(files) = std::fs::read_dir(root.join(FOLDER)) else {
            continue;
        };
        for file in files.flatten().map(|e| e.path()) {
            let json = file
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"));
            let Some(seen) = super::seen(&file).filter(|_| json) else {
                continue;
            };
            if read.get(&file) == Some(&seen) {
                continue;
            }
            if let Some(saved) = std::fs::read(&file)
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
            {
                found.push((root.clone(), file, seen, saved));
            }
        }
    }
    found
}

impl Index {
    /// Takes in library folders' index files read by [`read_changed`].
    pub fn take_shared(&mut self, found: Vec<Found>) {
        for (root, file, seen, saved) in found {
            self.merge(saved, Some(&network::kept(&root)));
            self.read.insert(file, seen);
        }
    }
}

/// Writes this computer's index file into each library folder there is, with what is in
/// that folder; gives what is in none of them, or in one that can't be written to, to be
/// kept in the settings folder.
pub(super) fn save(index: &mut Index) -> Saved {
    let mut rest = Saved {
        files: index.saved.files.clone(),
        records: index.saved.records.clone(),
        waiting: index.saved.waiting.clone(),
        families: index.saved.families.clone(),
    };
    let mut wrote_any = false;
    for root in index.roots.clone() {
        if network::is_location(&root) || !root.is_dir() {
            continue;
        }
        let mine = take_in(&mut rest, &root);
        let file = own_file(&root);
        let written = serde_json::to_vec_pretty(&mine)
            .is_ok_and(|b| powerwhittle_core::file::write_atomic(&file, &b).is_ok());
        wrote_any |= written;
        if written {
            if let Some(seen) = super::seen(&file) {
                index.read.insert(file, seen);
            }
        } else {
            // a folder that can't be written to (a read-only share): kept here instead
            give_back(&mut rest, mine, &root);
        }
    }
    // the library's families are in the folders written; else kept in the settings
    if wrote_any {
        rest.families = super::super::genus::Placed::default();
    }
    rest
}

/// Takes out of `all` what is in library folder `root`, kept from it.
fn take_in(all: &mut Saved, root: &Path) -> Saved {
    // the library's, not one folder's: written into every folder's file
    let mut mine = Saved {
        families: all.families.clone(),
        ..Saved::default()
    };
    let inside = |p: &Path| relative(root, p);
    let files: Vec<PathBuf> = all
        .files
        .keys()
        .filter(|f| inside(f).is_some())
        .cloned()
        .collect();
    for file in files {
        let known: Known = all.files.remove(&file).expect("listed");
        mine.files.insert(inside(&file).expect("inside"), known);
    }
    let records: Vec<_> = (all.records.iter())
        .filter(|(_, r)| inside(&r.path).is_some())
        .map(|(f, _)| f.clone())
        .collect();
    for fingerprint in records {
        let mut record = all.records.remove(&fingerprint).expect("listed");
        record.path = inside(&record.path).expect("inside");
        mine.records.insert(fingerprint, record);
    }
    let waiting: Vec<PathBuf> = all
        .waiting
        .keys()
        .filter(|f| inside(f).is_some())
        .cloned()
        .collect();
    for file in waiting {
        let tags = all.waiting.remove(&file).expect("listed");
        mine.waiting.insert(inside(&file).expect("inside"), tags);
    }
    mine
}

/// Puts back into `all` what [`take_in`] took out for `root`.
fn give_back(all: &mut Saved, mine: Saved, root: &Path) {
    let root = network::kept(root);
    for (file, known) in mine.files {
        all.files.insert(absolute(&root, &file), known);
    }
    for (fingerprint, mut record) in mine.records {
        record.path = absolute(&root, &record.path);
        all.records.insert(fingerprint, record);
    }
    for (file, tags) in mine.waiting {
        all.waiting.insert(absolute(&root, &file), tags);
    }
}
