//! Copies: files with the same contents. Two files share a [`Fingerprint`] when their size
//! and three pieces of them match; read whole, they are confirmed the same (or not) before
//! the Library calls them copies. Nothing is ever deleted for being a copy.

use super::{Fingerprint, Index, network};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

impl Index {
    /// `file`'s fingerprint, once it has one.
    pub fn fingerprint_of(&self, file: &Path) -> Option<&Fingerprint> {
        (self.saved.files.get(&network::kept(file))).map(|k| &k.fingerprint)
    }
}

/// `files` (sharing a fingerprint) sorted into sets with the same contents, each file read
/// whole: only sets of two or more, each in order. A file that can't be read is left out.
pub fn confirm(files: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    let mut same: BTreeMap<[u8; 32], Vec<PathBuf>> = BTreeMap::new();
    for file in files {
        if let Ok(hash) = whole(file) {
            same.entry(hash).or_default().push(file.clone());
        }
    }
    let mut sets: Vec<Vec<PathBuf>> = (same.into_values())
        .filter(|s| s.len() > 1)
        .map(|mut s| {
            s.sort();
            s
        })
        .collect();
    sets.sort();
    sets
}

/// The SHA-256 of all of `file`.
fn whole(file: &Path) -> std::io::Result<[u8; 32]> {
    let mut hash = Sha256::new();
    if crate::clipart::archive::is_member(file) {
        hash.update(crate::clipart::archive::bytes(file)?);
        return Ok(hash.finalize().into());
    }
    std::io::copy(&mut std::fs::File::open(file)?, &mut hash)?;
    Ok(hash.finalize().into())
}

#[cfg(test)]
mod tests {
    use super::super::{fingerprint, seen};
    use super::*;

    /// Files alike in the three pieces a fingerprint reads, but not in between, share a
    /// fingerprint and are told apart when read whole; true copies are kept together.
    #[test]
    fn copies_confirmed_whole() {
        let dir = std::env::temp_dir().join(format!("pw-copies-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut bytes = vec![7u8; 1_000_000];
        let (a, b, c) = (dir.join("a.stl"), dir.join("a_copy.stl"), dir.join("b.stl"));
        std::fs::write(&a, &bytes).unwrap();
        std::fs::write(&b, &bytes).unwrap();
        // a byte changed where no piece of the fingerprint is read
        bytes[300_000] = 8;
        std::fs::write(&c, &bytes).unwrap();
        let prints: Vec<_> = [&a, &b, &c]
            .iter()
            .map(|f| fingerprint::of(f).unwrap())
            .collect();
        assert!(prints[0] == prints[1] && prints[1] == prints[2]);
        let mut index = Index::default();
        let listed: Vec<_> = [&a, &b, &c]
            .iter()
            .map(|f| ((*f).clone(), seen(f)))
            .collect();
        let roots = [dir.clone()];
        for (file, s) in index.listed(&listed, &roots, &roots) {
            index.learn(&file, s, fingerprint::of(&file).ok(), None);
        }
        assert_eq!(index.fingerprint_of(&a), Some(&prints[0]));
        assert_eq!(index.fingerprint_of(&dir.join("nothing.stl")), None);
        assert_eq!(confirm(&[c, b.clone(), a.clone()]), [vec![a, b]]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
