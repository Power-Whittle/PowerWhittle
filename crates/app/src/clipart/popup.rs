//! The pop-up over a Library tile the pointer rests on: the file larger, its whole name,
//! its tags, and why it has no preview if it hasn't.

use super::{BITMAPS, Clipart, DRAWN, Entry, LARGE_ROWS, name, preview, set_tiles};
use eframe::egui;
use powerwhittle_i18n::tr;

/// The pop-up over a tile the pointer rests on: the file larger, its whole name, its tags,
/// and why it has no preview if it hasn't. Always the same size whether its picture is in
/// yet or not, so it doesn't jump about.
pub(super) fn enlarged(
    ui: &mut egui::Ui,
    clipart: &mut Clipart,
    entry: &Entry,
    tags: &[String],
    trouble: Option<&str>,
) {
    let edge = ui.spacing().interact_size.y * LARGE_ROWS;
    let square = egui::vec2(edge, edge);
    let extension = preview::extension(&entry.file);
    // a generated border's depth map is a model shown by its own picture
    let picture = BITMAPS.contains(&extension.as_str()) && entry.picture.is_none();
    let model = preview::MODELS.contains(&extension.as_str())
        || preview::DRAWINGS.contains(&extension.as_str())
        || entry.picture.is_some();
    if DRAWN.contains(&extension.as_str()) {
        let uri = format!("file://{}", entry.file.display());
        let (rect, _) = ui.allocate_exact_size(square, egui::Sense::hover());
        ui.put(rect, egui::Image::new(uri).fit_to_exact_size(square));
    } else if (picture || model) && trouble.is_none() {
        let source = if picture {
            Some(entry.file.as_path())
        } else {
            entry.picture.as_deref()
        };
        let (rect, _) = ui.allocate_exact_size(square, egui::Sense::hover());
        let (stamp, how) = clipart.preview_of(entry);
        let large = if clipart.rested(&entry.file, ui.ctx()) {
            match clipart.large.get_as(&entry.file, source, stamp, &how) {
                preview::Preview::Ready(texture) => Some(texture.clone()),
                _ => None,
            }
        } else {
            None
        };
        // the tile's own preview, stretched, until the larger one is in
        let shown =
            large.or_else(
                || match clipart.previews.get_as(&entry.file, source, stamp, &how) {
                    preview::Preview::Ready(texture) => Some(texture.clone()),
                    _ => None,
                },
            );
        match shown {
            Some(texture) => {
                ui.put(rect, egui::Image::new(&texture).fit_to_exact_size(square));
            }
            None => {
                egui::Spinner::new().paint_at(ui, rect.shrink(edge / 3.0));
            }
        }
    }
    ui.set_max_width(edge.max(ui.spacing().tooltip_width));
    ui.strong(set_tiles::label(entry));
    if entry.set.is_some() {
        ui.weak(name(&entry.file));
    }
    if !tags.is_empty() {
        ui.label(tr!("clipart-tags", tags = tags.join(", ")));
    }
    let suggested = clipart.suggested(&entry.file);
    if !suggested.is_empty() {
        ui.weak(tr!("clipart-suggested-tags", tags = suggested.join(", ")));
    }
    if let Some(trouble) = trouble {
        ui.weak(tr!("clipart-no-preview", trouble = trouble.to_string()));
    }
}
