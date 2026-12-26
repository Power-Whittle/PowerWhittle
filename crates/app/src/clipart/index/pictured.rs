//! What the ADV-Lib and Tag add-on saw in each file's picture: the tags it suggests, kept
//! by the file's contents like its other tags, so it looks at each file once whatever it is
//! called, and computers sharing the index share what it saw.

use super::{Fingerprint, Index, network};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

impl Index {
    /// The tags suggested from `file`'s picture, once the add-on has looked at it.
    pub fn pictured_of(&self, file: &Path) -> Option<&BTreeSet<String>> {
        let fingerprint = self.fingerprint_of(file)?;
        self.saved.records.get(fingerprint)?.pictured.as_ref()
    }

    /// Keeps the tags suggested from the picture of the file `fingerprint` stands for (seen
    /// at `file`); saved with what is learned, not at once, as many come in a row.
    pub fn set_pictured(&mut self, fingerprint: &Fingerprint, file: &Path, tags: BTreeSet<String>) {
        let record = self.saved.records.entry(fingerprint.clone()).or_default();
        record.pictured = Some(tags);
        if record.path.as_os_str().is_empty() {
            record.path = network::kept(file);
        }
        self.unsaved.get_or_insert_with(Instant::now);
    }

    /// Retag: forgets what was seen in the pictures of `files`, so the add-on looks again.
    pub fn forget_pictured(&mut self, files: &[std::path::PathBuf]) -> Result<(), String> {
        for file in files {
            if let Some(fingerprint) = self.fingerprint_of(file).cloned()
                && let Some(record) = self.saved.records.get_mut(&fingerprint)
            {
                record.pictured = None;
            }
        }
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{fingerprint, seen};
    use super::*;

    /// What was seen in a picture is kept for the file's contents, between runs, and
    /// forgotten on Retag.
    #[test]
    fn pictured_tags_follow_the_contents_and_are_forgotten_on_retag() {
        let dir = std::env::temp_dir().join(format!("pw-pictured-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("0330. Bull.stl");
        std::fs::write(&file, b"solid bull").unwrap();
        let store = dir.join("index.json");
        let mut index = Index::load_in_settings(Some(store.clone()), None);
        let roots = [dir.clone()];
        for (f, s) in index.listed(&[(file.clone(), seen(&file))], &roots, &roots) {
            index.learn(&f, s, fingerprint::of(&f).ok(), None);
        }
        let print = index.fingerprint_of(&file).cloned().unwrap();
        assert_eq!(index.pictured_of(&file), None);
        let tags: BTreeSet<String> = ["bull".to_owned()].into();
        index.set_pictured(&print, &file, tags.clone());
        assert_eq!(index.pictured_of(&file), Some(&tags));
        index.save_learnt(true).unwrap();
        let mut again = Index::load_in_settings(Some(store), None);
        assert_eq!(again.pictured_of(&file), Some(&tags));
        again.forget_pictured(std::slice::from_ref(&file)).unwrap();
        assert_eq!(again.pictured_of(&file), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
