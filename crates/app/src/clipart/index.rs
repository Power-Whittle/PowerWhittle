//! The Library's index: each file the Library has listed, known by its contents (its
//! [`Fingerprint`]) as well as its path, so what is kept about a file (its tags) follows it
//! when it is renamed, moved, or its share is mounted somewhere else. Files themselves are
//! never written to.
//!
//! It is kept in PowerWhittle's settings folder, or (Options ▸ Library ▸ Keep the Library
//! index) in a `.powerwhittle-library` folder in each library folder, where computers sharing
//! a network folder share it: see [`shared`].

mod copies;
pub(crate) mod fingerprint;
pub(crate) mod health;
mod missing;
mod pictured;
pub(crate) mod shared;
mod turns;

pub use copies::confirm;
pub use fingerprint::{Fingerprint, Fingerprinter, Seen, seen};
pub use health::Damage;

use super::network;
use super::preview::Turn;
use crate::options::IndexPlace;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How long files learned are kept unsaved, so fingerprinting a whole folder doesn't write
/// the index after every file.
const SAVE_EVERY: Duration = Duration::from_secs(5);

/// Where the index is kept: always in each library folder's sidecar (Folders). Settings is
/// left for tests, and is where a folder that can't be written to keeps its part.
static IN_FOLDERS: AtomicBool = AtomicBool::new(true);

/// Where the index is to be kept (Options always says Folders now).
pub fn set_place(place: IndexPlace) {
    IN_FOLDERS.store(place == IndexPlace::Folders, Ordering::Relaxed);
}

/// Where the index is to be kept, as set.
pub fn place() -> IndexPlace {
    if IN_FOLDERS.load(Ordering::Relaxed) {
        IndexPlace::Folders
    } else {
        IndexPlace::Settings
    }
}

/// What is kept about a file's contents, whatever it is called and wherever it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Record {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<String>,
    /// Where it was last seen (kept as [`network::kept`] keeps it).
    #[serde(default)]
    pub path: PathBuf,
    /// When its tags last changed, in milliseconds since 1970: where two computers' indexes
    /// disagree, the later change wins.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub changed: u64,
    /// Turn Preview: how its preview is turned.
    #[serde(default, skip_serializing_if = "Turn::is_none_ref")]
    pub turn: Turn,
    /// How big it is as its preview shows it: across, up, and deep (a picture's pixels,
    /// 0 deep), once a preview was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 3]>,
    /// The tags the ADV-Lib and Tag add-on suggested from its picture, once it has looked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pictured: Option<BTreeSet<String>>,
    /// When it was last brought into a job, in milliseconds since 1970 (0: never). Where
    /// two computers' indexes disagree, the later use wins.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub used: u64,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes it by reference"
)]
fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// A file listed: what it looked like when fingerprinted, and its fingerprint.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Known {
    #[serde(flatten)]
    pub seen: Seen,
    pub fingerprint: Fingerprint,
    /// What a check found wrong with it, if anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<Damage>,
}

/// The index as saved.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Saved {
    #[serde(default)]
    pub files: BTreeMap<PathBuf, Known>,
    #[serde(default)]
    pub records: BTreeMap<Fingerprint, Record>,
    /// Tags given to files not fingerprinted yet (or kept by path before there was an
    /// index), by path: they go onto the file's record once it is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub waiting: BTreeMap<PathBuf, BTreeSet<String>>,
    /// Where tags were put in the tag tree by hand: the library's, so in every folder's file.
    #[serde(
        default,
        skip_serializing_if = "crate::clipart::genus::Placed::is_empty"
    )]
    pub families: crate::clipart::genus::Placed,
}

/// The index, and where it is kept.
#[derive(Default)]
pub struct Index {
    pub(crate) saved: Saved,
    /// The index file in the settings folder; `None` keeps it only for this run.
    store: Option<PathBuf>,
    place: IndexPlace,
    /// Each library folder's shared index files read, and what each looked like then.
    pub(crate) read: HashMap<PathBuf, Seen>,
    /// The library folders, as they are on this computer: the shared index is written into
    /// each there is.
    pub(crate) roots: Vec<PathBuf>,
    /// Files that couldn't be fingerprinted, and what they looked like: not tried again
    /// until they change.
    unreadable: HashMap<PathBuf, Seen>,
    /// Since when something learned hasn't been saved.
    unsaved: Option<Instant>,
    /// The library folders last read in full (as kept), where a file not found is missing.
    reached: Vec<PathBuf>,
    /// The tags a set archive's manifest gives its models, by path (as kept): shown and
    /// searched as tags, never saved (the archive has them).
    pub(crate) fixed: HashMap<PathBuf, Vec<String>>,
}

impl Index {
    /// The index kept at `store` (where it is kept in the settings folder). The first time
    /// there is none, the tags kept by path at `old_tags` move over (that file is left as it
    /// is).
    pub fn load(store: Option<PathBuf>, old_tags: Option<&Path>) -> Self {
        let read = |p: &Path| std::fs::read(p).ok();
        let saved = match store.as_deref().and_then(read) {
            Some(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            None => Saved {
                waiting: old_tags
                    .and_then(read)
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or_default(),
                ..Saved::default()
            },
        };
        let mut index = Self {
            store,
            place: place(),
            ..Self::default()
        };
        index.merge(saved, None);
        index
    }

    /// As [`Self::load`], kept only in the settings folder: as a library folder that can't be
    /// written to keeps its part, for tests of that.
    #[cfg(test)]
    pub(crate) fn load_in_settings(store: Option<PathBuf>, old_tags: Option<&Path>) -> Self {
        Self {
            place: IndexPlace::Settings,
            ..Self::load(store, old_tags)
        }
    }

    /// Where it is kept now.
    pub fn place(&self) -> IndexPlace {
        self.place
    }

    /// Keeps it at `place` from now on, saving it there now.
    pub fn move_to(&mut self, place: IndexPlace) -> Result<(), String> {
        self.place = place;
        self.read.clear();
        self.save()
    }

    /// The tags `file` has, on its record once fingerprinted, else waiting for that.
    pub(crate) fn tags(&self, file: &Path) -> Option<&BTreeSet<String>> {
        let key = network::kept(file);
        match self.saved.files.get(&key) {
            Some(known) => self.saved.records.get(&known.fingerprint).map(|r| &r.tags),
            None => self.saved.waiting.get(&key),
        }
    }

    /// `file`'s tags to change: on its record once fingerprinted (marked as changed now),
    /// else waiting for that.
    pub(crate) fn tags_mut(&mut self, file: &Path) -> &mut BTreeSet<String> {
        let key = network::kept(file);
        match self.saved.files.get(&key) {
            Some(known) => {
                let record = self
                    .saved
                    .records
                    .entry(known.fingerprint.clone())
                    .or_default();
                record.changed = now();
                &mut record.tags
            }
            None => self.saved.waiting.entry(key).or_default(),
        }
    }

    /// Drops tags waiting for `file` if none are left.
    pub(crate) fn tidy(&mut self, file: &Path) {
        let key = network::kept(file);
        if self.saved.waiting.get(&key).is_some_and(BTreeSet::is_empty) {
            self.saved.waiting.remove(&key);
        }
    }

    /// The folders were read: `listed` are the files in them now, as each looks; `read` are
    /// the library folders read in full (reached, and not cut short at the most files
    /// listed), where a file the index knew and that isn't listed has gone; `roots` are all
    /// the library folders, there or not. Gives the files to fingerprint (new or changed).
    pub fn listed(
        &mut self,
        listed: &[(PathBuf, Option<Seen>)],
        read: &[PathBuf],
        roots: &[PathBuf],
    ) -> Vec<(PathBuf, Seen)> {
        self.roots = roots.to_vec();
        let kept: HashSet<PathBuf> = listed.iter().map(|(f, _)| network::kept(f)).collect();
        let read: Vec<PathBuf> = read.iter().map(|r| network::kept(r)).collect();
        self.reached.clone_from(&read);
        let before = self.saved.files.len();
        // gone, or moved elsewhere: its record stays, with where it was last seen
        (self.saved.files)
            .retain(|f, _| kept.contains(f) || !read.iter().any(|r| f.starts_with(r)));
        if self.saved.files.len() != before {
            self.unsaved.get_or_insert_with(Instant::now);
        }
        (listed.iter())
            .filter_map(|(file, seen)| {
                let seen = (*seen)?;
                let key = network::kept(file);
                let known = self.saved.files.get(&key).is_some_and(|k| k.seen == seen);
                let unreadable = self.unreadable.get(&key) == Some(&seen);
                (!known && !unreadable).then(|| (file.clone(), seen))
            })
            .collect()
    }

    /// Takes in `file`'s fingerprint, as it was when `seen`: its record is found by its
    /// contents, wherever it was before. Tags waiting for it go onto its record, and a file
    /// changed where it is takes its tags along to its new contents.
    pub fn learn(
        &mut self,
        file: &Path,
        seen: Seen,
        fingerprint: Option<Fingerprint>,
        damage: Option<Damage>,
    ) {
        let key = network::kept(file);
        let Some(fingerprint) = fingerprint else {
            self.unreadable.insert(key, seen);
            return;
        };
        self.unreadable.remove(&key);
        let new = Known {
            seen,
            fingerprint: fingerprint.clone(),
            damage,
        };
        let mut carried = self.saved.waiting.remove(&key).unwrap_or_default();
        if let Some(old) = self.saved.files.insert(key.clone(), new)
            && old.fingerprint != fingerprint
        {
            let shared = (self.saved.files.values()).any(|k| k.fingerprint == old.fingerprint);
            let before = if shared {
                self.saved.records.get(&old.fingerprint).cloned()
            } else {
                self.saved.records.remove(&old.fingerprint)
            };
            carried.extend(before.map_or_default(|r| r.tags));
        }
        let record = self.saved.records.entry(fingerprint).or_default();
        record.path = key;
        if !carried.is_subset(&record.tags) {
            record.tags.extend(carried);
            record.changed = now();
        }
        self.unsaved.get_or_insert_with(Instant::now);
    }

    /// Forgets `files` (deleted from disk): their records too, unless a copy is left.
    pub fn forget(&mut self, files: &[PathBuf]) -> Result<(), String> {
        let mut changed = false;
        for file in files {
            let key = network::kept(file);
            changed |= self.saved.waiting.remove(&key).is_some();
            if let Some(gone) = self.saved.files.remove(&key) {
                changed = true;
                let copy = (self.saved.files.values()).any(|k| k.fingerprint == gone.fingerprint);
                if !copy {
                    self.saved.records.remove(&gone.fingerprint);
                }
            }
        }
        if changed { self.save() } else { Ok(()) }
    }

    /// Takes in another index (a library folder's shared one, kept relative to `root`, or
    /// the settings folder's): records it has that this hasn't, or changed later, are taken.
    pub(crate) fn merge(&mut self, saved: Saved, root: Option<&Path>) {
        let at = |p: PathBuf| root.map_or_else(|| p.clone(), |r| shared::absolute(r, &p));
        for (fingerprint, mut record) in saved.records {
            record.path = at(record.path);
            if let Some(mine) = self.saved.records.get_mut(&fingerprint) {
                mine.used = mine.used.max(record.used);
            }
            match self.saved.records.get_mut(&fingerprint) {
                Some(mine) if mine.changed >= record.changed => {
                    // looking at a picture isn't a change of tags: whoever looked, it's kept
                    if mine.pictured.is_none() {
                        mine.pictured = record.pictured;
                    }
                }
                Some(mine) => {
                    mine.tags = record.tags;
                    mine.changed = record.changed;
                    if mine.pictured.is_none() {
                        mine.pictured = record.pictured;
                    }
                }
                None => {
                    self.saved.records.insert(fingerprint, record);
                }
            }
        }
        for (file, known) in saved.files {
            self.saved.files.entry(at(file)).or_insert(known);
        }
        if saved.families.changed > self.saved.families.changed {
            self.saved.families = saved.families;
        }
        for (file, tags) in saved.waiting {
            // kept by a share's mount, before shares were kept by their location
            let file = network::kept(&at(file));
            self.saved.waiting.entry(file).or_default().extend(tags);
        }
    }

    /// Saves what was learned, once it has waited [`SAVE_EVERY`] (or `now`).
    pub fn save_learnt(&mut self, now: bool) -> Result<(), String> {
        match self.unsaved {
            Some(since) if now || since.elapsed() >= SAVE_EVERY => self.save(),
            _ => Ok(()),
        }
    }

    /// Saves it where it is kept: in the settings folder, or in each library folder there
    /// is (what is in none of them, or in one that can't be written to, in the settings
    /// folder).
    pub fn save(&mut self) -> Result<(), String> {
        self.unsaved = None;
        let rest = match self.place {
            IndexPlace::Settings => None,
            IndexPlace::Folders => Some(shared::save(self)),
        };
        let Some(store) = &self.store else {
            return Ok(());
        };
        let bytes = serde_json::to_vec_pretty(rest.as_ref().unwrap_or(&self.saved))
            .map_err(|e| e.to_string())?;
        powerwhittle_core::file::write_atomic(store, &bytes).map_err(|e| {
            powerwhittle_i18n::tr!("clipart-could-not-save-tags", error = e.to_string())
        })
    }

    /// Where tags were put in the tag tree by hand.
    pub fn families(&self) -> &crate::clipart::genus::Placed {
        &self.saved.families
    }

    /// Puts `tag` in family `place` too (`yes`), or takes it out, and saves it.
    pub fn put_in_family(&mut self, tag: &str, place: &str, yes: bool) -> Result<(), String> {
        let families = &mut self.saved.families;
        families.put(tag, place, yes);
        families.changed = now();
        self.save()
    }

    /// Whether `file` has a fingerprint now.
    #[cfg(test)]
    pub fn knows(&self, file: &Path) -> bool {
        self.saved.files.contains_key(&network::kept(file))
    }
}

/// Now, in milliseconds since 1970.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests;
