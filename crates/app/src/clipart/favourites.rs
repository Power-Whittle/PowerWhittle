//! Favourites: a star on each tile (shown while the pointer is over it, and always once
//! set), Add to Favourites in the menu for many files at once, and Show ▸ Favourites. Kept
//! as a tag nobody can type, so it follows the file like its tags do.

use super::Clipart;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;
use std::path::{Path, PathBuf};

/// The star in the corner of `file`'s tile: click it to make the file a favourite or not.
/// Drawn only once set, or while the tile is `hovered`.
pub(super) fn star(
    ui: &egui::Ui,
    clipart: &mut Clipart,
    file: &Path,
    tile: egui::Rect,
    hovered: bool,
) {
    let set = clipart.index.is_favourite(file);
    let size = ui.spacing().interact_size.y * 0.8;
    let rect = egui::Rect::from_min_size(
        tile.left_top() + egui::vec2(2.0, 2.0),
        egui::vec2(size, size),
    );
    let response = ui.interact(
        rect,
        ui.make_persistent_id(("favourite", file)),
        egui::Sense::click(),
    );
    if !(set || hovered || response.hovered()) {
        return;
    }
    let response = response.on_hover_hint(if set {
        tr!("clipart-favourite-remove-hint")
    } else {
        tr!("clipart-favourite-add-hint")
    });
    let colour = if set {
        ui.visuals().warn_fg_color
    } else {
        ui.style().interact(&response).fg_stroke.color
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        if set { "★" } else { "☆" },
        egui::FontId::proportional(size),
        colour,
    );
    if response.clicked()
        && let Err(e) = clipart.index.set_favourite(&[file.to_path_buf()], !set)
    {
        clipart.trouble = Some(e);
    }
}

/// Add to Favourites (or Remove from Favourites, when all of `files` are), in a file's menu.
pub(super) fn menu(
    ui: &mut egui::Ui,
    clipart: &mut Clipart,
    files: &[PathBuf],
    label: impl Fn(&str) -> String,
) {
    let all = files.iter().all(|f| clipart.index.is_favourite(f));
    let key = if all {
        "clipart-menu-unfavourite"
    } else {
        "clipart-menu-favourite"
    };
    if ui.button(label(key)).clicked()
        && let Err(e) = clipart.index.set_favourite(files, !all)
    {
        clipart.trouble = Some(e);
    }
}
