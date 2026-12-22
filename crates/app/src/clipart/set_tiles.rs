//! How set archives look in the Library tab: a category in the folder tree named after its
//! set, tiles labelled as its manifest says, and the menu items that would change a file
//! (Delete from Disk) greyed out with the reason, since the archive is never written to.

use super::{Entry, Listing, Picked, archive, name};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::path::{Path, PathBuf};

/// The name a folder of the tree shows: a set archive's set name (and why it can't be read,
/// if it can't), any other folder's own; and the hint over it.
pub(super) fn folder_name(listing: &Listing, folder: &Path) -> (String, String) {
    let Some(set) = listing.sets.get(folder) else {
        return (name(folder), folder.display().to_string());
    };
    let count = listing.counts.get(folder).copied().unwrap_or(0);
    let hint = tr!(
        "clipart-archive-set-hint",
        file = name(folder),
        count = count
    );
    match &set.trouble {
        Some(why) => (
            tr!("clipart-archive-unreadable", name = set.name.clone()),
            format!("{hint}\n{why}"),
        ),
        None => (set.name.clone(), hint),
    }
}

/// What a tile is labelled: a set archive's model by its label, any other file by its name.
pub(super) fn label(entry: &Entry) -> String {
    entry
        .set
        .as_ref()
        .map_or_else(|| name(&entry.file), |s| s.label.clone())
}

/// What Open Folder (or Locate) asks for `folder`: a set archive is shown picked in its
/// folder, as a file is.
pub(super) fn show(listing: &Listing, folder: PathBuf) -> Picked {
    if listing.sets.contains_key(&folder) {
        Picked::Locate(folder)
    } else {
        Picked::ShowFolder(folder)
    }
}

/// Where a file is on disk to show: a model in a set archive is its archive.
pub(super) fn on_shelf(file: &Path) -> PathBuf {
    archive::split(file).map_or_else(|| file.to_path_buf(), |(zip, _)| zip)
}

/// The archive any of `files` is in, if one is.
pub(super) fn archive_of(files: &[PathBuf]) -> Option<PathBuf> {
    files
        .iter()
        .find_map(|f| archive::split(f).map(|(zip, _)| zip))
}

/// Delete from Disk, in a tile's menu: red, or greyed out with the reason when any of the
/// files picked is in a set archive. Whether it was clicked.
pub(super) fn delete_button(ui: &mut egui::Ui, files: &[PathBuf], words: String) -> bool {
    if let Some(zip) = archive_of(files) {
        ui.add_enabled(false, egui::Button::new(words))
            .on_disabled_hover_text(tr!("clipart-archive-in-set", archive = name(&zip)));
        return false;
    }
    let delete = egui::RichText::new(words).color(ui.visuals().error_fg_color);
    ui.button(delete)
        .on_hover_hint(tr!("clipart-deletes-the-file-for-good"))
        .clicked()
}

/// When a tile of a set archive starts to be dragged or opened, its model is taken out of
/// the archive in the background, so it is on disk by the time it is dropped.
pub(super) fn ready(response: &egui::Response, file: &Path) {
    if response.drag_started() || response.is_pointer_button_down_on() {
        archive::prepare(file);
    }
}

#[cfg(test)]
mod tests;
