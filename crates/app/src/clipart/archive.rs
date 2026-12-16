//! Set archives: a `.zip` in a library folder shows as a category of its own in the folder
//! tree, a tile for each model in it. A `manifest.json` at its root (`"format":
//! "powerwhittle-set"`, version 1) names the set, gives its tags and the tiles' order and
//! labels; without one (or with one this version can't read) the tiles are its model files,
//! by name.
//!
//! A model in an archive is known by a path inside the archive's path (`Letters.zip/A.stl`),
//! so tags, favourites and previews work as they do for loose files; its fingerprint is the
//! archive's with the model's path in it. The archive is never written to: a model is
//! read from it in the background, and taken out into the cache only to be opened.
//! Paths that would lead out of the cache (`..`, absolute) and models over
//! [`LARGEST`] are passed over.

use super::Importable;
use super::index::Seen;
use super::index::fingerprint;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The manifest's name, at the archive's root.
pub const MANIFEST: &str = "manifest.json";
/// The `format` a manifest has.
const FORMAT: &str = "powerwhittle-set";
/// The manifest version read.
const VERSION: u32 = 1;
/// The largest model taken out of an archive (a relief can be a few hundred MB; more than
/// this is more likely a broken or hostile archive).
pub const LARGEST: u64 = 1 << 30;
/// The largest manifest read.
const LARGEST_MANIFEST: u64 = 1 << 20;
/// The models an archive's tile can stand for, the most wanted to open first.
const MODELS: [&str; 4] = ["3mf", "stl", "obj", "ccclip"];

/// A set archive's manifest, as written.
#[derive(Debug, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    items: Vec<Item>,
}

/// One tile in a manifest: its label, its model in the forms it comes in, and its
/// heightmap.
#[derive(Debug, Deserialize)]
struct Item {
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    files: Vec<String>,
}

/// What is in a set archive, as the Library shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Set {
    /// Its name in the folder tree: the manifest's, else the archive's.
    pub name: String,
    /// What kind of set the manifest says it is ("Alphabet", "Set").
    pub kind: Option<String>,
    /// The manifest's tags, given to every tile.
    pub tags: Vec<String>,
    /// Its tiles, in order.
    pub tiles: Vec<Tile>,
    /// Whether a manifest was read.
    pub manifest: bool,
}

/// One tile of a set archive.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    /// Its label under the tile.
    pub label: String,
    /// The model opened, by its path in the archive (`/` between folders).
    pub member: String,
}

/// A set archive as the folder tree shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct About {
    /// Its name in the tree.
    pub name: String,
    /// What kind of set it is, if its manifest says.
    pub kind: Option<String>,
    /// The tags its manifest gives every model in it.
    pub tags: Vec<String>,
    /// Why it can't be read, if it can't.
    pub trouble: Option<String>,
}

impl About {
    /// What the tree shows of `set`.
    pub fn of(set: &Set) -> Self {
        Self {
            name: set.name.clone(),
            kind: set.kind.clone(),
            tags: set.tags.clone(),
            trouble: None,
        }
    }

    /// An archive at `zip` that can't be read, and why.
    pub fn unreadable(zip: &Path, trouble: &str) -> Self {
        Self {
            name: super::name(zip),
            trouble: Some(trouble.to_owned()),
            ..Self::default()
        }
    }
}

/// Where a tile of a set archive is in its set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InSet {
    /// Its label under the tile.
    pub label: String,
    /// Its place in the set, from 0.
    pub rank: usize,
}

/// The tags each model of a set archive in `entries` gets from its archive in `sets`.
pub(super) fn tags_of(
    entries: &[super::Entry],
    sets: &std::collections::BTreeMap<PathBuf, About>,
) -> Vec<(PathBuf, Vec<String>)> {
    (entries.iter())
        .filter(|e| e.set.is_some())
        .filter_map(|e| {
            let (zip, _) = split(&e.file)?;
            let tags = &sets.get(&zip)?.tags;
            (!tags.is_empty()).then(|| (e.file.clone(), tags.clone()))
        })
        .collect()
}

/// `gone` (files missing), a set archive's models as the archive, once.
pub(super) fn as_archives(gone: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    gone.map(|g| split(&g).map_or(g, |(zip, _)| zip))
        .filter(|g| seen.insert(g.clone()))
        .collect()
}

/// Whether `path` is named as a zip.
pub fn is_archive(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

/// The archive `path` is in, and its path in the archive (`/` between folders), going by
/// the path alone (nothing is read): the outermost folder named as a zip.
pub fn split(path: &Path) -> Option<(PathBuf, String)> {
    let zip = (path.ancestors().skip(1))
        .filter(|a| is_archive(a))
        .last()?;
    let rest = path.strip_prefix(zip).ok()?;
    let member = (rest.components())
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    (!member.is_empty()).then(|| (zip.to_path_buf(), member))
}

/// Whether `path` is a model in an archive (by its path alone).
pub fn is_member(path: &Path) -> bool {
    split(path).is_some()
}

/// [`split`], when the archive is a file there now (a folder named as a zip isn't one).
pub fn member_of(path: &Path) -> Option<(PathBuf, String)> {
    split(path).filter(|(zip, _)| zip.is_file())
}

/// The path a model `member` in archive `zip` is known by.
pub fn path_of(zip: &Path, member: &str) -> PathBuf {
    let mut path = zip.to_path_buf();
    path.extend(member.split('/').filter(|p| !p.is_empty()));
    path
}

/// Whether `member` (a path in an archive) stays inside the folder it is taken out into:
/// no `..`, no root or drive, no empty name.
pub fn safe(member: &str) -> bool {
    let normal = member.replace('\\', "/");
    !normal.is_empty()
        && !normal.starts_with('/')
        && !normal.contains(':')
        && Path::new(&normal)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

/// What is in archive `zip`: its tiles (of the files in it something in `importable`
/// imports), and its manifest's name and tags.
pub fn read(zip: &Path, importable: &Importable) -> Result<Set, String> {
    let file = std::fs::File::open(zip).map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(|e| e.to_string())?;
    // every model in it that can be taken out safely, by its name
    let mut members: HashMap<String, u64> = HashMap::new();
    for i in 0..archive.len() {
        let Ok(entry) = archive.by_index_raw(i) else {
            continue;
        };
        let Ok(name) = entry.name().map(std::borrow::Cow::into_owned) else {
            continue;
        };
        if entry.is_dir() || !safe(&name) || entry.size() > LARGEST {
            continue;
        }
        members.insert(name, entry.size());
    }
    let stem = zip
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let opens = |files: &[&str]| opening(files, importable);
    if let Some(manifest) = manifest(&mut archive) {
        let tiles = (manifest.items.iter())
            .filter_map(|item| {
                let there: Vec<&str> = (item.files.iter())
                    .map(String::as_str)
                    .filter(|f| members.contains_key(*f))
                    .collect();
                let member = opens(&there)?;
                let label = (item.label.clone())
                    .filter(|l| !l.trim().is_empty())
                    .unwrap_or_else(|| stem_of(&member));
                Some(Tile { label, member })
            })
            .collect();
        return Ok(Set {
            name: (manifest.name)
                .filter(|n| !n.trim().is_empty())
                .unwrap_or(stem),
            kind: manifest.kind,
            tags: manifest.tags,
            tiles,
            manifest: true,
        });
    }
    // no manifest: each model once (its forms together), by name
    let mut names: Vec<&String> = members.keys().collect();
    names.sort();
    let mut forms: Vec<(String, Vec<&str>)> = vec![];
    for name in names {
        let key = without_extension(name);
        match forms.iter_mut().find(|(k, _)| *k == key) {
            Some((_, files)) => files.push(name),
            None => forms.push((key, vec![name])),
        }
    }
    let tiles = (forms.iter())
        .filter_map(|(_, files)| {
            let member = opens(files)?;
            Some(Tile {
                label: stem_of(&member),
                member,
            })
        })
        .collect();
    Ok(Set {
        name: stem,
        tiles,
        ..Set::default()
    })
}

/// The manifest in `archive`, when it has one this version reads.
fn manifest<R: std::io::Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> Option<Manifest> {
    let mut bytes = vec![];
    let entry = archive.by_name(MANIFEST).ok()?;
    entry.take(LARGEST_MANIFEST).read_to_end(&mut bytes).ok()?;
    let manifest: Manifest = match serde_json::from_slice(&bytes) {
        Ok(m) => m,
        Err(e) => {
            log::warn!("A set archive's manifest didn't read ({e}): its models are listed by name");
            return None;
        }
    };
    if manifest.format != FORMAT || manifest.version != VERSION {
        log::warn!(
            "A set archive's manifest is {} version {}, not one this version reads: its models are listed by name",
            manifest.format,
            manifest.version
        );
        return None;
    }
    Some(manifest)
}

/// Of `files` (one model's forms), the one opened: a 3MF if it can be imported, else the
/// first that can.
fn opening(files: &[&str], importable: &Importable) -> Option<String> {
    let extension = |f: &str| super::preview::extension(Path::new(f));
    let can = |f: &&&str| {
        let e = extension(f);
        MODELS.contains(&e.as_str()) && importable.contains(&e)
    };
    (files.iter().filter(can))
        .min_by_key(|f| usize::from(extension(f) != "3mf"))
        .map(|f| (*f).to_owned())
}

/// `member`'s name without its folders or extension.
fn stem_of(member: &str) -> String {
    Path::new(member)
        .file_stem()
        .map_or_else(|| member.to_owned(), |s| s.to_string_lossy().into_owned())
}

/// `member` without its extension, its folders kept.
fn without_extension(member: &str) -> String {
    match member.rsplit_once('.') {
        Some((before, after)) if !after.contains('/') => before.to_owned(),
        _ => member.to_owned(),
    }
}

/// What has been read of each archive, by what it looked like then, so an archive is read
/// once while it is unchanged (the Library reads its folders every few seconds).
type Known = HashMap<PathBuf, (Seen, Vec<String>, Arc<Result<Set, String>>)>;

fn known() -> &'static Mutex<Known> {
    static KNOWN: std::sync::OnceLock<Mutex<Known>> = std::sync::OnceLock::new();
    KNOWN.get_or_init(Mutex::default)
}

/// [`read`], read again only once `zip` has changed.
pub fn read_kept(zip: &Path, importable: &Importable) -> Arc<Result<Set, String>> {
    let seen = fingerprint::seen(zip);
    let mut kinds: Vec<String> = importable.iter().cloned().collect();
    kinds.sort();
    if let (Some(seen), Ok(known)) = (seen, known().lock())
        && let Some((was, had, set)) = known.get(zip)
        && *was == seen
        && *had == kinds
    {
        return set.clone();
    }
    let set = Arc::new(read(zip, importable));
    if let (Some(seen), Ok(mut known)) = (seen, known().lock()) {
        known.insert(zip.to_path_buf(), (seen, kinds, set.clone()));
    }
    set
}

/// The bytes of model `member` in archive `zip`, refused past [`LARGEST`].
pub fn read_member(zip: &Path, member: &str) -> std::io::Result<Vec<u8>> {
    if !safe(member) {
        return Err(std::io::Error::other(format!(
            "{member} leads out of its archive"
        )));
    }
    let file = std::fs::File::open(zip)?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(std::io::Error::other)?;
    let entry = archive.by_name(member).map_err(std::io::Error::other)?;
    if entry.size() > LARGEST {
        return Err(std::io::Error::other(format!(
            "{member} is too big to take out of its archive"
        )));
    }
    let mut bytes = Vec::with_capacity(usize::try_from(entry.size()).unwrap_or(0));
    // a header that lies about the size is stopped too
    entry.take(LARGEST + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LARGEST {
        return Err(std::io::Error::other(format!(
            "{member} is too big to take out of its archive"
        )));
    }
    Ok(bytes)
}

/// The size of model `member` in archive `zip`.
pub fn member_size(zip: &Path, member: &str) -> std::io::Result<u64> {
    let file = std::fs::File::open(zip)?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(std::io::Error::other)?;
    let entry = archive.by_name(member).map_err(std::io::Error::other)?;
    Ok(entry.size())
}

/// `path`'s bytes: a model in an archive read from it, any other file from disk.
pub fn bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    match member_of(path) {
        Some((zip, member)) => read_member(&zip, &member),
        None => std::fs::read(path),
    }
}

/// Reads all of archive `zip`, each file checked against its checksum: whether it is whole.
/// The archive is checked as one file.
pub fn whole(zip: &Path) -> bool {
    let Ok(file) = std::fs::File::open(zip) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(std::io::BufReader::new(file)) else {
        return false;
    };
    (0..archive.len()).all(|i| {
        archive.by_index(i).is_ok_and(|entry| {
            // read through to the end, where the checksum is compared
            std::io::copy(&mut entry.take(LARGEST + 1), &mut std::io::sink()).is_ok()
        })
    })
}

/// Where a model of archive `zip` is taken out to: in `cache`, in a folder named after the
/// archive's fingerprint, so a changed archive's models are taken out again.
fn taken_out_to(cache: &Path, zip: &Path, member: &str) -> std::io::Result<PathBuf> {
    let print = fingerprint::of(zip)?;
    let mut at = cache.join(print.as_str());
    at.extend(member.split('/'));
    Ok(at)
}

/// `path` as a file on disk to open: a model in an archive taken out into `cache` (once:
/// it is kept there while the archive is unchanged), any other file as it is.
pub fn on_disk_in(path: &Path, cache: &Path) -> Result<PathBuf, String> {
    let Some((zip, member)) = member_of(path) else {
        return Ok(path.to_path_buf());
    };
    let said = |e: std::io::Error| {
        powerwhittle_i18n::tr!(
            "clipart-archive-could-not-open",
            name = member.clone(),
            archive = super::name(&zip),
            error = e.to_string()
        )
    };
    if !safe(&member) {
        return Err(said(std::io::Error::other("unsafe path")));
    }
    let at = taken_out_to(cache, &zip, &member).map_err(said)?;
    let size = member_size(&zip, &member).map_err(said)?;
    if std::fs::metadata(&at).is_ok_and(|m| m.len() == size) {
        // marked as used, so [`prune`] keeps it
        let _ = std::fs::File::options()
            .write(true)
            .open(&at)
            .and_then(|f| f.set_modified(std::time::SystemTime::now()));
        return Ok(at);
    }
    let started = std::time::Instant::now();
    let bytes = read_member(&zip, &member).map_err(said)?;
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder).map_err(said)?;
    }
    powerwhittle_core::file::write_atomic(&at, &bytes).map_err(said)?;
    log::info!(
        "Took {member} out of {} ({} bytes) in {:?}",
        zip.display(),
        bytes.len(),
        started.elapsed()
    );
    Ok(at)
}

/// [`on_disk_in`] the Library's cache of models taken out of archives.
pub fn on_disk(path: &Path) -> Result<PathBuf, String> {
    match crate::files::library_archives_path() {
        Some(cache) => on_disk_in(path, &cache),
        None if is_member(path) => Err(powerwhittle_i18n::tr!(
            "clipart-archive-no-cache",
            name = super::name(path)
        )),
        None => Ok(path.to_path_buf()),
    }
}

/// Starts taking `path` out of its archive in the background, if it is in one and hasn't
/// been this run, so it is on disk by the time it is dropped or opened.
pub fn prepare(path: &Path) {
    static TAKING: std::sync::OnceLock<Mutex<HashSet<PathBuf>>> = std::sync::OnceLock::new();
    if !is_member(path) {
        return;
    }
    let taking = TAKING.get_or_init(Mutex::default);
    if !taking
        .lock()
        .is_ok_and(|mut t| t.insert(path.to_path_buf()))
    {
        return;
    }
    let path = path.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("library archive".into())
        .spawn(move || {
            powerwhittle_priority::lower_this_thread();
            // taken out once a run: tried again only if it couldn't be
            if let Err(e) = on_disk(&path) {
                log::warn!("{e}");
                if let Ok(mut t) = taking.lock() {
                    t.remove(&path);
                }
            }
        });
}

/// Deletes from `cache` the models taken out of archives not opened for `unused`, and the
/// folders left empty.
pub fn prune(cache: &Path, unused: std::time::Duration) {
    let Ok(read) = std::fs::read_dir(cache) else {
        return;
    };
    for path in read.flatten().map(|e| e.path()) {
        if path.is_dir() {
            prune(&path, unused);
            // only removed once empty
            let _ = std::fs::remove_dir(&path);
        } else {
            let old = std::fs::metadata(&path)
                .and_then(|m| m.modified())
                .is_ok_and(|t| t.elapsed().is_ok_and(|e| e > unused));
            if old {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
