//! Restoring a backup: read whole and checked before anything is shown, a preview of each part
//! (what the backup holds against what is here now), then each part skipped, merged into what
//! is here or put back in place of it, as the user chose.
//!
//! Nothing is written until every file to write has been worked out, so a backup that is
//! damaged, or a file here that a merge cannot read, changes nothing. Each file is then
//! written beside its place and moved over it, so none is ever left half written.

use crate::{
    ADD_ON_RECORD, ADD_ONS, Entry, Error, FILES, Manifest, Part, Place, SECRETS, place_files,
    read_manifest, sha256,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

/// The end of a restored file's name while it is being written, before it takes its place.
const TEMPORARY: &str = ".restoring";

/// How a part of a backup is restored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    /// Left as it is here.
    Skip,
    /// What the backup has that is not here is added; everything here is kept as it is.
    Merge,
    /// Made as the backup has it: its files put back, and the part's files it did not have
    /// taken away.
    Replace,
}

impl Way {
    /// Its name's key in the app's words (`backup-way-merge`); its description is the key's
    /// `.tooltip`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Skip => "backup-way-skip",
            Self::Merge => "backup-way-merge",
            Self::Replace => "backup-way-replace",
        }
    }
}

impl Part {
    /// The ways it can be restored. Settings are one set of choices, so only replaced. The
    /// add-ons list only says where each add-on came from (its program is not in the backup),
    /// and the unsigned code allowed is asked about again rather than taken from a file that
    /// could have come from anyone: both are shown, never restored.
    pub fn ways(self) -> &'static [Way] {
        match self {
            Self::Settings => &[Way::Skip, Way::Replace],
            Self::AddOns | Self::UnsignedAllowed => &[Way::Skip],
            Self::Machines
            | Self::BitLibrary
            | Self::Materials
            | Self::Templates
            | Self::Brushes
            | Self::Gadgets
            | Self::Library
            | Self::Words => &[Way::Skip, Way::Merge, Way::Replace],
        }
    }

    /// Whether `path` is where one of its files goes: never outside the settings folder, and
    /// never another part's file.
    fn owns(self, path: &str) -> bool {
        let plain = |name: &str| {
            !name.is_empty() && name != "." && name != ".." && !name.contains(['\\', ':', '\0'])
        };
        if !path.split('/').all(plain) {
            return false;
        }
        self.places().iter().any(|place| match place {
            Place::File(name) => path == *name,
            Place::Folder(name) => path
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with('/')),
            Place::AddOnRecords => {
                matches!(
                    path.split('/').collect::<Vec<_>>()[..],
                    [ADD_ONS, _, ADD_ON_RECORD]
                )
            }
        })
    }
}

/// A backup read whole, every file checked against its manifest: ready to preview and
/// restore, whatever happens to the file it came from.
#[derive(Clone, Debug)]
pub struct Opened {
    pub manifest: Manifest,
    files: Vec<(Entry, Vec<u8>)>,
}

/// Reads the backup `file` whole. One that is not a backup, is damaged, or puts a file
/// anywhere its part does not keep files, is refused.
pub fn open(file: &Path) -> Result<Opened, Error> {
    let manifest = read_manifest(file)?;
    let damaged = |why: String| Error::Damaged(file.to_owned(), why);
    let reading = std::fs::File::open(file).map_err(|e| Error::File(file.to_owned(), e))?;
    let mut zip = zip::ZipArchive::new(reading).map_err(|_| Error::NotABackup(file.to_owned()))?;
    let mut seen = BTreeSet::new();
    let mut files = Vec::with_capacity(manifest.files.len());
    for entry in &manifest.files {
        let path = &entry.path;
        if !manifest.parts.contains(&entry.part) || !entry.part.owns(path) {
            return Err(damaged(format!("{path} is not where its part's files go")));
        }
        if !seen.insert(path.as_str()) {
            return Err(damaged(format!("{path} is in it twice")));
        }
        let mut bytes = vec![];
        zip.by_name(&format!("{FILES}{path}"))
            .map_err(|_| damaged(format!("{path} is missing")))?
            .take(entry.size.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|_| damaged(format!("{path} cannot be read")))?;
        if bytes.len() as u64 != entry.size || sha256(&bytes) != entry.sha256 {
            return Err(damaged(format!("{path} is not as it was backed up")));
        }
        files.push((entry.clone(), bytes));
    }
    Ok(Opened { manifest, files })
}

/// One part of a backup as the preview shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub part: Part,
    /// How many things it holds in the backup: bits, machines, words, files...
    pub in_backup: usize,
    /// How many it holds here now.
    pub here: usize,
    /// How many in the backup are not here: what Merge would add.
    pub not_here: usize,
    /// The ways it can be restored ([`Part::ways`]).
    pub ways: &'static [Way],
}

/// What to restore: each part's way (a part not named is skipped), and whether the backup's
/// [`SECRETS`] are restored too. Without that, the ones here are kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub ways: BTreeMap<Part, Way>,
    pub secrets: bool,
}

/// How a file's contents are counted and merged.
enum Shape {
    /// One thing: kept as it is when merging.
    Whole,
    /// One thing a line.
    Lines,
    /// JSON listing things: an array, or an object by key. `Some` names the key of the list
    /// the file is for (`tools`), counted alone though every list in it is merged.
    List(Option<&'static str>),
}

fn shape(path: &str) -> Shape {
    match path {
        "machines.json" => Shape::List(Some("machines")),
        "tools.json" => Shape::List(Some("tools")),
        "materials.json" => Shape::List(Some("materials")),
        "clipart.json" | "library-tags.json" | "unsigned-code-allowed.json" => Shape::List(None),
        "words.txt" => Shape::Lines,
        _ => Shape::Whole,
    }
}

/// What a thing in a list is known by: its name (a bit, a machine, a material), else its
/// path (a bit group) or id, else all of it.
fn identity(value: &Value) -> String {
    ["name", "path", "id"]
        .iter()
        .find_map(|key| value.get(key).and_then(Value::as_str))
        .or_else(|| value.as_str())
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// The things the file at `path` holds, each known by its file and its identity. One that
/// will not read is one thing.
fn items(path: &str, bytes: &[u8]) -> Vec<String> {
    let mine = |item: &str| format!("{path}\u{0}{item}");
    match shape(path) {
        Shape::Whole => vec![mine("")],
        Shape::Lines => String::from_utf8_lossy(bytes)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(mine)
            .collect(),
        Shape::List(key) => {
            let Ok(json) = serde_json::from_slice::<Value>(bytes) else {
                return vec![mine("")];
            };
            let list = key.map_or(Some(&json), |key| json.get(key));
            match list {
                Some(Value::Array(things)) => things.iter().map(|t| mine(&identity(t))).collect(),
                Some(Value::Object(things)) => things.keys().map(|k| mine(k)).collect(),
                _ => vec![],
            }
        }
    }
}

/// `backup` merged into `here`: every object's keys missing here added, every list's things
/// missing here (by [`identity`]) added at its end, and everything here kept as it is.
fn merge_json(here: &mut Value, backup: Value) {
    match (here, backup) {
        (Value::Object(here), Value::Object(backup)) => {
            for (key, value) in backup {
                match here.get_mut(&key) {
                    Some(mine) => merge_json(mine, value),
                    None => {
                        here.insert(key, value);
                    }
                }
            }
        }
        (Value::Array(here), Value::Array(backup)) => {
            let mut have: HashSet<String> = here.iter().map(identity).collect();
            for value in backup {
                if have.insert(identity(&value)) {
                    here.push(value);
                }
            }
        }
        // a single setting here is kept
        _ => {}
    }
}

/// The file at `path` with `backup`'s things merged into what is here; `None` when either
/// will not read.
fn merged(path: &str, here: &[u8], backup: &[u8]) -> Option<Vec<u8>> {
    match shape(path) {
        Shape::Whole => Some(here.to_vec()),
        Shape::Lines => {
            let mine = std::str::from_utf8(here).ok()?;
            let theirs = std::str::from_utf8(backup).ok()?;
            let mut have: HashSet<&str> = mine.lines().map(str::trim).collect();
            // in the backup's order, each once
            let missing: Vec<&str> = theirs
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && have.insert(line))
                .collect();
            if missing.is_empty() {
                return Some(here.to_vec());
            }
            let mut text = mine.to_owned();
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            for line in missing {
                text.push_str(line);
                text.push('\n');
            }
            Some(text.into_bytes())
        }
        Shape::List(_) => {
            let mut mine = serde_json::from_slice::<Value>(here).ok()?;
            let theirs = serde_json::from_slice::<Value>(backup).ok()?;
            let before = mine.clone();
            merge_json(&mut mine, theirs);
            if mine == before {
                Some(here.to_vec())
            } else {
                Some(serde_json::to_vec_pretty(&mine).expect("JSON serialises"))
            }
        }
    }
}

/// The value at `keys` in `json`, if there is one.
fn at<'a>(json: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().try_fold(json, |at, key| at.get(key))
}

/// Takes the value at `keys` out of `json`.
fn take(json: &mut Value, keys: &[&str]) -> Option<Value> {
    let (last, path) = keys.split_last()?;
    let mut at = json;
    for key in path {
        at = at.get_mut(key)?;
    }
    at.as_object_mut()?.remove(*last)
}

/// Puts `value` at `keys` in `json`, making the objects on the way; nothing where something
/// on the way is not an object.
fn put(json: &mut Value, keys: &[&str], value: Value) {
    let Some((last, path)) = keys.split_last() else {
        return;
    };
    let mut at = json;
    for key in path {
        let Some(object) = at.as_object_mut() else {
            return;
        };
        at = object
            .entry(*key)
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
    }
    if let Some(object) = at.as_object_mut() {
        object.insert((*last).to_owned(), value);
    }
}

/// The backup's file at `path` as it is put back over `here` (the file there now, if any):
/// each of [`SECRETS`] in it is the backup's when `secrets` is set and the backup has it, else
/// the one here, so a backup that left them out never wipes them.
fn with_secrets(path: &str, backup: &[u8], here: Option<&[u8]>, secrets: bool) -> Vec<u8> {
    let keys: Vec<&[&str]> = SECRETS
        .iter()
        .filter(|(file, _)| *file == path)
        .map(|(_, keys)| *keys)
        .collect();
    if keys.is_empty() {
        return backup.to_vec();
    }
    let Ok(mut json) = serde_json::from_slice::<Value>(backup) else {
        return backup.to_vec();
    };
    let here: Option<Value> = here.and_then(|b| serde_json::from_slice(b).ok());
    let before = json.clone();
    for keys in keys {
        let theirs = take(&mut json, keys).filter(|_| secrets);
        let mine = || here.as_ref().and_then(|h| at(h, keys)).cloned();
        if let Some(value) = theirs.or_else(mine) {
            put(&mut json, keys, value);
        }
    }
    if json == before {
        backup.to_vec()
    } else {
        serde_json::to_vec_pretty(&json).expect("JSON serialises")
    }
}

/// The file at `path`, `None` when it is not there.
fn read_if_there(path: &Path) -> Result<Option<Vec<u8>>, Error> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::File(path.to_owned(), e)),
    }
}

/// Writes `bytes` beside `path`, then moves it over `path`: never half written.
fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let failed = |e| Error::File(path.to_owned(), e);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| Error::File(folder.to_owned(), e))?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(TEMPORARY);
    let temporary = PathBuf::from(temporary);
    let written = std::fs::File::create(&temporary)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&temporary, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written.map_err(failed)
}

impl Opened {
    /// The files it holds of `part`.
    fn files_of(&self, part: Part) -> impl Iterator<Item = &(Entry, Vec<u8>)> {
        self.files.iter().filter(move |(e, _)| e.part == part)
    }

    /// Whether it holds any of [`SECRETS`], to offer to restore them.
    pub fn has_secrets(&self) -> bool {
        self.files.iter().any(|(entry, bytes)| {
            SECRETS
                .iter()
                .filter(|(file, _)| *file == entry.path)
                .any(|(_, keys)| {
                    serde_json::from_slice::<Value>(bytes)
                        .is_ok_and(|json| at(&json, keys).is_some())
                })
        })
    }

    /// Each part it holds, in its order: how many things it holds, how many the settings
    /// folder `config` holds now, and the ways it can be restored.
    pub fn preview(&self, config: &Path) -> Vec<Look> {
        self.manifest
            .parts
            .iter()
            .map(|&part| {
                let backup: BTreeSet<String> = self
                    .files_of(part)
                    .flat_map(|(e, bytes)| items(&e.path, bytes))
                    .collect();
                let here: BTreeSet<String> = part
                    .places()
                    .iter()
                    .flat_map(|place| place_files(config, place).unwrap_or_default())
                    .filter_map(|path| {
                        let bytes = std::fs::read(config.join(&path)).ok()?;
                        Some(items(&path, &bytes))
                    })
                    .flatten()
                    .collect();
                Look {
                    part,
                    in_backup: backup.len(),
                    here: here.len(),
                    not_here: backup.difference(&here).count(),
                    ways: part.ways(),
                }
            })
            .collect()
    }

    /// Restores it into the settings folder `config` as `plan` says: the parts restored. A
    /// part the backup does not hold is left alone. Every file is worked out first, so a way
    /// the part does not offer, or a file here a merge cannot read, changes nothing.
    pub fn restore(&self, config: &Path, plan: &Plan) -> Result<Vec<Part>, Error> {
        if let Some((&part, &way)) = plan
            .ways
            .iter()
            .find(|(part, way)| !part.ways().contains(way))
        {
            return Err(Error::NotOffered(part, way));
        }
        let mut writes: Vec<(PathBuf, Vec<u8>)> = vec![];
        let mut removes: Vec<PathBuf> = vec![];
        let mut restored = vec![];
        for &part in &self.manifest.parts {
            let way = plan.ways.get(&part).copied().unwrap_or(Way::Skip);
            if way == Way::Skip {
                continue;
            }
            restored.push(part);
            for place in part.places() {
                if let Place::Folder(name) = place {
                    let folder = config.join(name);
                    if folder.is_symlink() {
                        return Err(Error::Linked(folder));
                    }
                }
            }
            for (entry, bytes) in self.files_of(part) {
                let to = config.join(&entry.path);
                let here = read_if_there(&to)?;
                let bytes = match (way, here) {
                    (Way::Merge, Some(here)) => {
                        let merged = merged(&entry.path, &here, bytes)
                            .ok_or_else(|| Error::CannotMerge(to.clone()))?;
                        if merged == here {
                            continue;
                        }
                        merged
                    }
                    (_, here) => with_secrets(&entry.path, bytes, here.as_deref(), plan.secrets),
                };
                writes.push((to, bytes));
            }
            if way == Way::Replace {
                let backed: BTreeSet<&str> =
                    self.files_of(part).map(|(e, _)| e.path.as_str()).collect();
                for place in part.places() {
                    for path in place_files(config, place)? {
                        if !backed.contains(path.as_str()) {
                            removes.push(config.join(path));
                        }
                    }
                }
            }
        }
        for (path, bytes) in &writes {
            write_atomically(path, bytes)?;
        }
        for path in &removes {
            std::fs::remove_file(path).map_err(|e| Error::File(path.clone(), e))?;
        }
        Ok(restored)
    }
}

#[cfg(test)]
mod tests;
