//! Files the index knew that are gone, and files that are there but damaged: a missing file
//! keeps its record (tags, where it was last seen) until it turns up again, is found with
//! Find It Again, or is forgotten.

use super::{Damage, Fingerprint, Index, network};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

impl Index {
    /// What is wrong with `file`, if a check found anything (one that couldn't be read at
    /// all is unreadable).
    pub fn damage(&self, file: &Path) -> Option<Damage> {
        let key = network::kept(file);
        if self.unreadable.contains_key(&key) {
            return Some(Damage::Unreadable);
        }
        self.saved.files.get(&key).and_then(|k| k.damage)
    }

    /// Keeps what a thorough check found wrong with `file` (`None`: nothing).
    pub fn set_damage(&mut self, file: &Path, damage: Option<Damage>) {
        if let Some(known) = self.saved.files.get_mut(&network::kept(file))
            && known.damage != damage
        {
            known.damage = damage;
            self.unsaved.get_or_insert_with(std::time::Instant::now);
        }
    }

    /// Where each missing file was last seen: files with a record whose contents are no
    /// longer anywhere in the library, last seen in a library folder read in full (one
    /// that couldn't be reached shows as that, not as hundreds of missing files).
    pub fn missing(&self) -> Vec<PathBuf> {
        let present: HashSet<&Fingerprint> =
            self.saved.files.values().map(|k| &k.fingerprint).collect();
        let mut gone: Vec<PathBuf> = (self.saved.records.iter())
            .filter(|(f, _)| !present.contains(f))
            .map(|(_, r)| r.path.clone())
            .filter(|p| self.reached.iter().any(|r| p.starts_with(r)))
            .collect();
        gone.sort();
        gone.dedup();
        gone
    }

    /// Forgets the missing file last seen at `last`, tags and all (a set archive: every
    /// model that was in it).
    pub fn forget_missing(&mut self, last: &Path) -> Result<(), String> {
        let present: HashSet<Fingerprint> = self
            .saved
            .files
            .values()
            .map(|k| k.fingerprint.clone())
            .collect();
        (self.saved.records).retain(|f, r| !r.path.starts_with(last) || present.contains(f));
        self.save()
    }

    /// Looks through `folder` and the folders in it for the missing file last seen at
    /// `last`, by its contents (so a renamed copy is found too); where it is, if found.
    /// Only files of the right size are read.
    pub fn find_in(&self, last: &Path, folder: &Path) -> Option<PathBuf> {
        let (fingerprint, _) = (self.saved.records.iter()).find(|(_, r)| r.path == last)?;
        let size = fingerprint.size()?;
        let mut waiting = vec![folder.to_path_buf()];
        while let Some(dir) = waiting.pop() {
            let Ok(read) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in read.flatten() {
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                let path = entry.path();
                if kind.is_dir() {
                    waiting.push(path);
                } else if kind.is_file()
                    && entry.metadata().is_ok_and(|m| m.len() == size)
                    && super::fingerprint::of(&path).ok().as_ref() == Some(fingerprint)
                {
                    return Some(path);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::super::{IndexPlace, fingerprint, seen};
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pw-missing-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("library")).unwrap();
        dir
    }

    fn read(index: &mut Index, root: &Path) {
        let listed: Vec<_> = (std::fs::read_dir(root).unwrap().flatten())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .map(|p| {
                let s = seen(&p);
                (p, s)
            })
            .collect();
        let roots = [root.to_path_buf()];
        for (file, seen) in index.listed(&listed, &roots, &roots) {
            let damage = super::super::health::quick(&file);
            index.learn(&file, seen, fingerprint::of(&file).ok(), damage);
        }
    }

    /// A file gone from a folder read in full is missing, tags kept, where it was last
    /// seen; Find It Again finds it elsewhere by its contents, under any name; Forget lets
    /// it go.
    #[test]
    fn missing_found_and_forgotten() {
        let dir = folder("found");
        let root = dir.join("library");
        let eagle = root.join("eagle.stl");
        std::fs::write(&eagle, b"solid eagle").unwrap();
        let mut index = Index::default();
        read(&mut index, &root);
        index.add_tag(std::slice::from_ref(&eagle), "bird").unwrap();
        assert_eq!(index.missing(), [] as [PathBuf; 0]);
        let elsewhere = dir.join("backup/birds");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("decoy.stl"), b"solid other").unwrap();
        std::fs::rename(&eagle, elsewhere.join("renamed.stl")).unwrap();
        read(&mut index, &root);
        assert_eq!(index.missing(), std::slice::from_ref(&eagle));
        let kept = index.saved.records.values().next().unwrap();
        assert!(kept.tags.contains("bird"), "tags kept while missing");
        assert_eq!(
            index.find_in(&eagle, &dir.join("backup")),
            Some(elsewhere.join("renamed.stl"))
        );
        assert_eq!(index.find_in(&eagle, &root), None);
        index.forget_missing(&eagle).unwrap();
        assert_eq!(index.missing(), [] as [PathBuf; 0]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A folder not read (a share not reached) has no missing files.
    #[test]
    fn nothing_missing_where_not_read() {
        let dir = folder("unread");
        let root = dir.join("library");
        let eagle = root.join("eagle.stl");
        std::fs::write(&eagle, b"solid eagle").unwrap();
        let mut index = Index::default();
        read(&mut index, &root);
        std::fs::remove_file(&eagle).unwrap();
        index.listed(&[], &[], std::slice::from_ref(&root));
        assert_eq!(index.missing(), [] as [PathBuf; 0]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The quick check's finding is kept with the file, between runs; a thorough check's
    /// replaces it; a file that can't be read at all is unreadable.
    #[test]
    fn damage_is_kept() {
        let dir = folder("damage");
        let root = dir.join("library");
        let store = dir.join("index.json");
        let empty = root.join("empty.stl");
        std::fs::write(&empty, b"").unwrap();
        let mut index = Index::load(Some(store.clone()), None);
        index.move_to(IndexPlace::Settings).unwrap();
        read(&mut index, &root);
        assert_eq!(index.damage(&empty), Some(Damage::Empty));
        index.save_learnt(true).unwrap();
        let mut index = Index::load(Some(store), None);
        assert_eq!(index.damage(&empty), Some(Damage::Empty));
        index.set_damage(&empty, None);
        assert_eq!(index.damage(&empty), None);
        let locked = root.join("locked.stl");
        index.learn(
            &locked,
            super::super::Seen {
                size: 1,
                modified: 1,
            },
            None,
            None,
        );
        assert_eq!(index.damage(&locked), Some(Damage::Unreadable));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
