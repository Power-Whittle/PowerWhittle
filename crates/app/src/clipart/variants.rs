//! Variants of one design (`0325. Welcome_1` to `_4`, `0326. Odin_original`) shown as one
//! tile with a count on it; clicking the count shows them all, and again folds them away.
//! Options ▸ Library ▸ Group variants turns it off.

use super::{Clipart, Entry};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static GROUPED: AtomicBool = AtomicBool::new(true);

/// Options ▸ Library ▸ Group variants, as set (from Options).
pub fn set_grouped(yes: bool) {
    GROUPED.store(yes, Ordering::Relaxed);
}

/// The name `file`'s versions share (lower case, without a trailing `_2` or `_original`),
/// and whether `file` is the plain one, without either.
fn base(file: &Path) -> (String, bool) {
    let stem = (file.file_stem()).map_or_else(String::new, |s| s.to_string_lossy().to_lowercase());
    let cut = stem.strip_suffix("_original").or_else(|| {
        let (before, number) = stem.rsplit_once('_')?;
        (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some(before)
    });
    match cut {
        Some(before) if !before.trim().is_empty() => (before.to_owned(), false),
        _ => (stem, true),
    }
}

/// Which files are one design's versions: those in one folder, of one type, whose names
/// differ only by a trailing `_2` or `_original`.
fn key(file: &Path) -> (Option<&Path>, String, String) {
    let extension =
        (file.extension()).map_or_else(String::new, |e| e.to_string_lossy().to_lowercase());
    (file.parent(), base(file).0, extension)
}

/// `shown`, each design's versions folded into one tile (the plain one, or else the first),
/// unless that tile is in `opened`; and how many versions each folded or opened tile stands
/// for. Missing files aren't grouped.
pub fn group<'a>(
    shown: Vec<&'a Entry>,
    opened: &HashSet<PathBuf>,
) -> (Vec<&'a Entry>, HashMap<PathBuf, usize>) {
    if !GROUPED.load(Ordering::Relaxed) {
        return (shown, HashMap::new());
    }
    let mut designs: HashMap<_, Vec<&Entry>> = HashMap::new();
    // a set archive's models are each a tile of their own, as the set says
    for entry in shown.iter().filter(|e| !e.missing && e.set.is_none()) {
        designs.entry(key(&entry.file)).or_default().push(entry);
    }
    let mut lead: HashMap<&Path, &Path> = HashMap::new();
    let mut versions = HashMap::new();
    for members in designs.values().filter(|m| m.len() > 1) {
        let first = (members.iter())
            .find(|e| base(&e.file).1)
            .unwrap_or(&members[0]);
        versions.insert(first.file.clone(), members.len());
        for member in members {
            lead.insert(&member.file, &first.file);
        }
    }
    let folded = shown
        .into_iter()
        .filter(|e| match lead.get(e.file.as_path()) {
            Some(first) => *first == e.file || opened.contains(*first),
            None => true,
        })
        .collect();
    (folded, versions)
}

/// The count on a tile standing for `versions` versions of one design: click it to show
/// them all, or fold them away again.
pub(super) fn count(
    ui: &egui::Ui,
    clipart: &mut Clipart,
    file: &Path,
    tile: egui::Rect,
    versions: usize,
) {
    let opened = clipart.opened.contains(file);
    let words = if opened {
        tr!("clipart-variants-open", count = versions)
    } else {
        tr!("clipart-variants", count = versions)
    };
    let font = egui::TextStyle::Small.resolve(ui.style());
    let galley = (ui.painter()).layout_no_wrap(words, font, ui.visuals().strong_text_color());
    let pad = egui::vec2(4.0, 1.0);
    let size = galley.size() + 2.0 * pad;
    let rect = egui::Rect::from_min_size(tile.right_bottom() - size - egui::vec2(2.0, 2.0), size);
    let response = ui
        .interact(
            rect,
            ui.make_persistent_id(("variants", file)),
            egui::Sense::click(),
        )
        .on_hover_hint(tr!("clipart-variants-hint"));
    let visuals = ui.style().interact(&response);
    ui.painter().rect_filled(rect, 3.0, visuals.bg_fill);
    ui.painter()
        .galley(rect.min + pad, galley, visuals.text_color());
    if response.clicked() && !clipart.opened.remove(file) {
        clipart.opened.insert(file.to_path_buf());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> Entry {
        super::super::missing::entry(PathBuf::from("/lib").join(name))
    }

    #[test]
    fn names_of_versions() {
        let base = |n: &str| base(Path::new(n));
        assert_eq!(base("0325. Welcome_1.stl"), ("0325. welcome".into(), false));
        assert_eq!(
            base("0326. Odin_Original.stl"),
            ("0326. odin".into(), false)
        );
        assert_eq!(base("0326. Odin.stl"), ("0326. odin".into(), true));
        assert_eq!(base("snow_man.stl"), ("snow_man".into(), true));
        assert_eq!(base("_2.stl"), ("_2".into(), true));
    }

    /// Versions fold into the plain one (or the first), counted; opened, all show; other
    /// files, and other types, are left alone.
    #[test]
    fn versions_fold_into_one() {
        let mut all: Vec<Entry> = [
            "0325. Welcome_1.stl",
            "0325. Welcome_2.stl",
            "0326. Odin.stl",
            "0326. Odin_original.stl",
            "0326. Odin_1.svg",
            "0330. Bull.stl",
        ]
        .into_iter()
        .map(entry)
        .collect();
        for e in &mut all {
            e.missing = false;
        }
        let names = |shown: &[&Entry]| -> Vec<String> {
            shown.iter().map(|e| super::super::name(&e.file)).collect()
        };
        let (shown, versions) = group(all.iter().collect(), &HashSet::new());
        assert_eq!(
            names(&shown),
            [
                "0325. Welcome_1.stl",
                "0326. Odin.stl",
                "0326. Odin_1.svg",
                "0330. Bull.stl"
            ]
        );
        let odin = PathBuf::from("/lib/0326. Odin.stl");
        assert_eq!(versions.get(&odin), Some(&2));
        assert_eq!(
            versions.get(&PathBuf::from("/lib/0325. Welcome_1.stl")),
            Some(&2)
        );
        assert_eq!(versions.len(), 2);
        let (shown, _) = group(all.iter().collect(), &HashSet::from([odin]));
        assert_eq!(shown.len(), 5);
    }
}
