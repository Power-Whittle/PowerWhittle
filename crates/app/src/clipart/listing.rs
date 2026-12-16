//! Reading the Library's folders: every file something imports in them and the folders in
//! them, what kind each is, and a model's picture beside it.

use super::{BITMAPS, Entry, Greys, Importable, Kind, LOCKED, Listing, index, limits, preview};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Whether the picture at `path` is stored in shades of grey (read from its header only).
pub(super) fn is_grey(path: &Path) -> bool {
    use image::ImageDecoder as _;
    image::ImageReader::open(path)
        .ok()
        .and_then(|r| r.with_guessed_format().ok())
        .and_then(|r| r.into_decoder().ok())
        .is_some_and(|d| {
            use image::ColorType::{L8, L16, La8, La16};
            matches!(d.color_type(), L8 | La8 | L16 | La16)
        })
}

/// Everything in `roots` and the folders in them, however deep. Hidden folders are passed
/// over, and so are links to folders, which can lead round in a circle; a folder added
/// inside another one added is read once, as part of it.
pub(super) fn read_all(roots: &[PathBuf], importable: &Importable, greys: &mut Greys) -> Listing {
    read_most(roots, importable, greys, limits::most())
}

/// [`read_all`], stopping once `most` files are listed.
pub(super) fn read_most(
    roots: &[PathBuf],
    importable: &Importable,
    greys: &mut Greys,
    most: usize,
) -> Listing {
    let mut all = Listing::default();
    for root in &outermost(roots) {
        let mut waiting = vec![root.clone()];
        while let Some(folder) = waiting.pop() {
            if all.entries.len() >= most {
                all.full = true;
                break;
            }
            let mut read = list(&folder, importable, greys);
            read.entries
                .extend(sets(&folder, importable, &mut all.sets));
            for entry in &read.entries {
                // a set archive's models count in the archive, however deep they are in it
                let at = match super::archive::split(&entry.file) {
                    Some((zip, _)) if entry.set.is_some() => zip,
                    _ => entry.file.parent().map_or_default(Path::to_path_buf),
                };
                for folder in at.ancestors().take_while(|a| a.starts_with(root)) {
                    *all.counts.entry(folder.to_path_buf()).or_default() += 1;
                }
            }
            // a set archive that can't be read is in the tree too, saying so
            let broken = (all.sets.iter())
                .filter(|(zip, set)| set.trouble.is_some() && zip.parent() == Some(&folder));
            for (zip, _) in broken {
                for folder in zip.ancestors().take_while(|a| a.starts_with(root)) {
                    all.counts.entry(folder.to_path_buf()).or_default();
                }
            }
            all.entries.append(&mut read.entries);
            all.locked.append(&mut read.locked);
            waiting.extend(subfolders(&folder));
        }
    }
    all.entries.sort_by(order);
    all
}

/// The order tiles are listed in: by path, the models of a set archive in the set's order.
pub(super) fn order(a: &Entry, b: &Entry) -> std::cmp::Ordering {
    let key = |e: &Entry| match &e.set {
        Some(set) => (super::archive::split(&e.file).map(|(zip, _)| zip), set.rank),
        None => (None, 0),
    };
    let ((za, ra), (zb, rb)) = (key(a), key(b));
    let (pa, pb) = (
        za.as_deref().unwrap_or(&a.file),
        zb.as_deref().unwrap_or(&b.file),
    );
    pa.cmp(pb)
        .then(ra.cmp(&rb))
        .then_with(|| a.file.cmp(&b.file))
}

/// The models in the set archives in `folder`, each archive's name and tags kept in `sets`
/// (one that can't be read too, with nothing in it).
fn sets(
    folder: &Path,
    importable: &Importable,
    sets: &mut std::collections::BTreeMap<PathBuf, super::archive::About>,
) -> Vec<Entry> {
    use super::archive;
    let Ok(read) = std::fs::read_dir(folder) else {
        return vec![];
    };
    let mut zips: Vec<PathBuf> = (read.flatten())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| e.path())
        .filter(|p| archive::is_archive(p))
        .collect();
    zips.sort();
    let mut entries = vec![];
    for zip in zips {
        let read = archive::read_kept(&zip, importable);
        let set = match read.as_ref() {
            Ok(set) => set,
            Err(e) => {
                sets.insert(zip.clone(), archive::About::unreadable(&zip, e));
                continue;
            }
        };
        sets.insert(zip.clone(), archive::About::of(set));
        let stamp = preview::stamp(&zip).unwrap_or(0);
        let seen = index::seen(&zip);
        entries.extend(set.tiles.iter().enumerate().map(|(rank, tile)| {
            let file = archive::path_of(&zip, &tile.member);
            Entry {
                // each model's preview its own, changed when its archive is
                stamp: stamp ^ preview::stamp_of_contents(&tile.member, preview::Turn::default()),
                seen,
                missing: false,
                kind: Kind::Model,
                picture: None,
                set: Some(archive::InSet {
                    label: tile.label.clone(),
                    rank,
                }),
                file,
            }
        }));
    }
    entries
}

/// The folders in `folder`, but not hidden ones or links to folders.
fn subfolders(folder: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(folder) else {
        return vec![];
    };
    read.flatten()
        // the entry's own type: a link to a folder isn't one
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| e.path())
        .collect()
}

/// The files in `folder` (not the folders in it) that something imports, by name; a
/// model's picture goes with it. `greys` remembers which pictures are greyscale, so each
/// is read once.
pub(super) fn list(folder: &Path, importable: &Importable, greys: &mut Greys) -> Listing {
    let Ok(read) = std::fs::read_dir(folder) else {
        return Listing::default();
    };
    let mut locked = vec![];
    let mut files: Vec<PathBuf> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let extension = preview::extension(p);
            if LOCKED.contains(&extension.as_str()) {
                locked.push(p.clone());
            }
            importable.contains(&extension)
        })
        .collect();
    files.sort();
    locked.sort();
    let stem = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().to_lowercase());
    let is = |p: &Path, kinds: &[&str]| kinds.contains(&preview::extension(p).as_str());
    let pictures: HashMap<String, &PathBuf> = (files.iter())
        .filter(|p| is(p, &preview::PICTURES))
        .filter_map(|p| Some((stem(p)?, p)))
        .collect();
    // a generated border (its depth map with a recipe beside it) is a model, its picture
    // the one saved with it
    let tiles: HashMap<&PathBuf, PathBuf> = (files.iter())
        .filter(|p| is(p, &["png"]))
        .filter_map(|p| Some((p, powerwhittle_border_tile::of_depth_map(p)?.picture)))
        .collect();
    let picture_of = |p: &Path| {
        if let Some(picture) = tiles.get(&p.to_path_buf()) {
            return files.iter().find(|f| *f == picture);
        }
        is(p, &preview::MODELS)
            .then(|| pictures.get(&stem(p)?).copied())
            .flatten()
    };
    let taken: HashSet<&PathBuf> = files.iter().filter_map(|p| picture_of(p)).collect();
    let entries = (files.iter())
        .filter(|p| !taken.contains(p))
        .map(|file| {
            let picture = picture_of(file).cloned();
            let stamp = preview::stamp(picture.as_deref().unwrap_or(file)).unwrap_or(0);
            let kind = if is(file, &preview::MODELS) || tiles.contains_key(file) {
                Kind::Model
            } else if is(file, &BITMAPS) {
                let grey = match greys.get(file) {
                    Some(&(had, grey)) if had == stamp => grey,
                    _ => {
                        let grey = is_grey(file);
                        greys.insert(file.clone(), (stamp, grey));
                        grey
                    }
                };
                if grey { Kind::DepthMap } else { Kind::Picture }
            } else {
                Kind::Drawing
            };
            Entry {
                stamp,
                seen: index::seen(file),
                missing: false,
                set: None,
                file: file.clone(),
                picture,
                kind,
            }
        })
        .collect();
    Listing {
        entries,
        locked,
        ..Listing::default()
    }
}

/// `folders` without any inside another of them (or the same again): each is in the
/// library once, as part of the outermost, which keeps its place.
pub(super) fn outermost(folders: &[PathBuf]) -> Vec<PathBuf> {
    let inside = |i: usize, folder: &PathBuf| {
        (folders.iter().enumerate())
            .any(|(j, other)| j != i && folder.starts_with(other) && (folder != other || j < i))
    };
    (folders.iter().enumerate())
        .filter(|&(i, f)| !inside(i, f))
        .map(|(_, f)| f.clone())
        .collect()
}
