//! The size of the Library's thumbnails: Ctrl+wheel over the tiles (or a pinch) makes them
//! larger or smaller, the plain wheel still scrolls, and the size is kept for next time.

use super::{Clipart, THUMBNAIL_RANGE, THUMBNAIL_ROWS};
use eframe::egui;

/// The thumbnails' edge, in rows of the theme's interactive height, after this frame's
/// Ctrl+wheel over `ui`.
pub(super) fn thumbnail_rows(ui: &egui::Ui, clipart: &mut Clipart) -> f32 {
    let rows = clipart.view.thumbnail.unwrap_or(THUMBNAIL_ROWS);
    if !ui.rect_contains_pointer(ui.clip_rect()) {
        return rows;
    }
    // egui turns Ctrl+wheel (and a pinch) into a zoom, and doesn't scroll with it
    let zoom = ui.input(egui::InputState::zoom_delta);
    if (zoom - 1.0).abs() < 1e-3 {
        return rows;
    }
    let (least, most) = THUMBNAIL_RANGE;
    let rows = (rows * zoom).clamp(least, most);
    clipart.view.thumbnail = Some(rows);
    clipart.view.save(clipart.store.as_deref());
    rows
}
