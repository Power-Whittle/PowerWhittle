//! Open Large: the Library in a large window of its own, with the same folders, files,
//! search and menus as the panel, for looking through a big library. While it is open the
//! panel says so; closing it brings the Library back to the panel.

use super::{Clipart, Listing, Picked};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint as _;
use powerwhittle_i18n::tr;

/// Open Large (in the panel) or Put Back (in the window), beside the Folders heading.
pub(super) fn toggle(ui: &mut egui::Ui, clipart: &mut Clipart) {
    let (words, hint) = if clipart.large_open {
        (tr!("clipart-put-back"), tr!("clipart-put-back-hint"))
    } else {
        (tr!("clipart-open-large"), tr!("clipart-open-large-hint"))
    };
    if ui.small_button(words).on_hover_hint(hint).clicked() {
        clipart.large_open = !clipart.large_open;
    }
}

/// In the panel while the large window is open: a line saying where the Library is.
pub(super) fn placeholder(ui: &mut egui::Ui, clipart: &mut Clipart) {
    ui.weak(tr!("clipart-in-large-window"));
    if ui.button(tr!("clipart-put-back")).clicked() {
        clipart.large_open = false;
    }
}

/// The large window: the folders down the left, the files filling the rest.
pub(super) fn window(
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
                    picked = super::folders(ui, clipart, listing).or(picked.take());
                });
            egui::CentralPanel::default().show(ui, |ui| {
                if clipart.folders.is_empty() {
                    return;
                }
                egui::ScrollArea::vertical()
                    .id_salt("library_large_files")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let files = super::files(ui, clipart, listing, reading, levels);
                        picked = files.or(picked.take());
                    });
            });
        });
    if !open {
        clipart.large_open = false;
    }
    picked
}
