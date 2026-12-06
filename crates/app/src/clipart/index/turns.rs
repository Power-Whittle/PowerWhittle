//! What the Library's previews are kept by: a file's contents and how Turn Preview turned
//! it, so a file renamed, moved, or on a share mounted elsewhere keeps its preview.

use super::{Fingerprint, Index, Seen, network};
use crate::clipart::preview::Turn;
use std::path::{Path, PathBuf};

impl Index {
    /// `file`'s fingerprint, if it was made from the file as it is now (`seen`): one made
    /// before the file last changed is no good for its preview.
    pub fn current_fingerprint(&self, file: &Path, seen: Option<Seen>) -> Option<&Fingerprint> {
        let known = self.saved.files.get(&network::kept(file))?;
        (Some(known.seen) == seen).then_some(&known.fingerprint)
    }

    /// How Turn Preview turned `file`'s preview.
    pub fn turn_of(&self, file: &Path) -> Turn {
        (self.fingerprint_of(file))
            .and_then(|f| self.saved.records.get(f))
            .map_or_else(Turn::default, |r| r.turn)
    }

    /// How big `file` is as its preview shows it (across, up, deep), once known.
    pub fn size_of(&self, file: &Path) -> Option<[f32; 3]> {
        (self.fingerprint_of(file))
            .and_then(|f| self.saved.records.get(f))
            .and_then(|r| r.size)
    }

    /// Keeps how big `file` was found to be, as its preview shows it.
    #[expect(clippy::cast_possible_truncation, reason = "sizes, kept roughly")]
    pub fn set_size(&mut self, file: &Path, size: [f64; 3]) {
        let size = Some(size.map(|v| v as f32));
        let Some(fingerprint) = self.fingerprint_of(file).cloned() else {
            return;
        };
        let record = self.saved.records.entry(fingerprint).or_default();
        if record.size != size {
            record.size = size;
            if record.path.as_os_str().is_empty() {
                record.path = network::kept(file);
            }
            self.unsaved.get_or_insert_with(std::time::Instant::now);
        }
    }

    /// Turns each of `files`' previews by `how`, those fingerprinted (the rest are left
    /// as they are until they are).
    pub fn set_turn(
        &mut self,
        files: &[PathBuf],
        how: impl Fn(Turn) -> Turn,
    ) -> Result<(), String> {
        for file in files {
            let Some(fingerprint) = self.fingerprint_of(file).cloned() else {
                continue;
            };
            let record = self.saved.records.entry(fingerprint).or_default();
            record.turn = how(record.turn);
            record.changed = super::now();
            if record.path.as_os_str().is_empty() {
                record.path = network::kept(file);
            }
        }
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{fingerprint, seen};
    use super::*;

    /// A turn is kept for the file's contents, between runs and when it's renamed; a
    /// fingerprint is current only while the file is as it was.
    #[test]
    fn turns_kept() {
        let dir = std::env::temp_dir().join(format!("pw-turns-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("library")).unwrap();
        let (root, store) = (dir.join("library"), dir.join("index.json"));
        let eagle = root.join("eagle.stl");
        std::fs::write(&eagle, b"solid eagle").unwrap();
        let learn = |index: &mut Index, file: &Path| {
            let roots = [root.clone()];
            for (f, s) in index.listed(&[(file.to_path_buf(), seen(file))], &roots, &roots) {
                index.learn(&f, s, fingerprint::of(&f).ok(), None);
            }
        };
        let mut index = Index::load_in_settings(Some(store.clone()), None);
        learn(&mut index, &eagle);
        assert!(index.current_fingerprint(&eagle, seen(&eagle)).is_some());
        let stale = Some(Seen {
            size: 1,
            modified: 1,
        });
        assert_eq!(index.current_fingerprint(&eagle, stale), None);
        index
            .set_turn(std::slice::from_ref(&eagle), |t| t.turned(1))
            .unwrap();
        index
            .set_turn(std::slice::from_ref(&eagle), Turn::turned_over)
            .unwrap();
        let mut index = Index::load_in_settings(Some(store), None);
        let renamed = root.join("bald eagle.stl");
        std::fs::rename(&eagle, &renamed).unwrap();
        learn(&mut index, &renamed);
        assert_eq!(
            index.turn_of(&renamed),
            Turn::default().turned(1).turned_over()
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
