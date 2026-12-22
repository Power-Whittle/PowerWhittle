//! The Library: a large window of its own (Clipart Library opens it), with the folders, My
//! Folders and tags down the left and the files filling the rest, for looking through a big
//! library.

use super::{Clipart, Listing, Picked};
use eframe::egui;
use powerwhittle_i18n::tr;

impl Clipart {
    /// Opens the Library's window.
    pub fn open_window(&mut self) {
        self.large_open = true;
    }

    /// Whether the Library's window is open.
    #[cfg(test)]
    pub fn window_open(&self) -> bool {
        self.large_open
    }
}

/// The window: the folders down the left, the files filling the rest.
fn shown(
    ctx: &egui::Context,
    clipart: &mut Clipart,
    listing: &Listing,
    reading: bool,
    levels: &[(u64, String)],
) -> Option<Picked> {
    let mut open = true;
    let mut picked = None;
    let screen = ctx.content_rect();
    egui::Window::new(tr!("clipart-library"))
        .open(&mut open)
        .default_size(screen.size() * 0.8)
        .default_pos(screen.min + screen.size() * 0.1)
        .resizable(true)
        .collapsible(false)
        .show(ctx, |ui| {
            egui::Panel::left("library_large_folders")
                .resizable(true)
                .default_size(ui.available_width() * 0.25)
                .show(ui, |ui| {
                    // a long folder or tag name is cut short (…), not let widen the pane
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    picked = super::folders(ui, clipart, listing).or(picked.take());
                });
            egui::CentralPanel::default().show(ui, |ui| {
                if clipart.folders.is_empty() {
                    return;
                }
                let files = super::files(ui, clipart, listing, reading, levels);
                picked = files.or(picked.take());
            });
        });
    if !open {
        clipart.large_open = false;
    }
    picked
}

/// The Library's window, while open (Clipart Library opens it); what was asked for, if
/// anything. `levels` are the job's, by id and name, for the Add to Level menu. A tile
/// dragged out carries its file, for the views to import where it is dropped.
pub fn window(
    ctx: &egui::Context,
    clipart: &mut Clipart,
    importable: &super::Importable,
    levels: &[(u64, String)],
) -> Option<Picked> {
    if !clipart.large_open {
        return None;
    }
    drawn(ctx, clipart, importable, |clipart, listing, reading| {
        shown(ctx, clipart, listing, reading, levels)
    })
}

/// The Library laid out in `ui` in one column, as its window lays it out in two: for tests.
#[cfg(test)]
pub(super) fn panel(
    ui: &mut egui::Ui,
    clipart: &mut Clipart,
    importable: &super::Importable,
    levels: &[(u64, String)],
) -> Option<Picked> {
    let ctx = ui.ctx().clone();
    drawn(&ctx, clipart, importable, |clipart, listing, reading| {
        let picked = super::folders(ui, clipart, listing);
        if clipart.folders.is_empty() {
            return picked;
        }
        super::files(ui, clipart, listing, reading, levels).or(picked)
    })
}

/// The Library brought up to date, drawn by `draw` (given the files listed, and whether
/// they are still being read), and its Properties window.
fn drawn(
    ctx: &egui::Context,
    clipart: &mut Clipart,
    importable: &super::Importable,
    draw: impl FnOnce(&mut Clipart, &Listing, bool) -> Option<Picked>,
) -> Option<Picked> {
    clipart.previews.update(ctx);
    clipart.large.update(ctx);
    clipart.refresh(ctx, importable);
    #[cfg(test)]
    {
        clipart.drawn = 0;
    }
    // taken out while drawn, so the tiles can change the rest of the Library
    let taken = clipart.listing.take();
    let none = Listing::default();
    let listing = taken.as_ref().map_or(&none, |(_, _, l)| l);
    let picked = draw(clipart, listing, taken.is_none());
    if clipart.listing.is_none() {
        clipart.listing = taken;
    }
    let picked = super::import_pack::window(ctx, clipart).or(picked);
    match super::properties::window(ctx, &mut clipart.properties) {
        Some(super::properties::Asked::Locate(file)) => {
            Some(Picked::Locate(super::set_tiles::on_shelf(&file)))
        }
        None => picked,
    }
}
