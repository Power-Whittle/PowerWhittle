//! The window's chrome drawn the same way everywhere: how a menu's groups are set apart
//! (Options ▸ Appearance ▸ Menu groups).

use super::egui;
use crate::options::MenuGroups;

/// A window's main action (Save Toolpaths, Trace, Replace): filled and bold, so the next
/// step stands out from the buttons beside it.
pub(super) fn primary(ui: &egui::Ui, text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).strong()).fill(ui.visuals().selection.bg_fill)
}

/// Keeps Options ▸ Appearance ▸ Menu groups where every menu can read it.
pub(super) fn set_menu_groups(ctx: &egui::Context, groups: MenuGroups) {
    ctx.data_mut(|d| d.insert_temp(menu_groups_id(), groups));
}

fn menu_groups_id() -> egui::Id {
    egui::Id::unique("menu_groups")
}

/// How a menu's groups are set apart (see [`set_menu_groups`]).
pub(super) fn menu_groups(ctx: &egui::Context) -> MenuGroups {
    ctx.data(|d| d.get_temp(menu_groups_id()))
        .unwrap_or_default()
}

/// One group of a menu or drop-down, the `n`th from the top: after a thin line (Lines), or in
/// a box of its own (Boxes); its items one under another, filling its width.
pub(super) fn menu_group(ui: &mut egui::Ui, n: usize, add: impl FnOnce(&mut egui::Ui)) {
    let fill = |ui: &mut egui::Ui| {
        ui.set_min_width(ui.available_width());
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), add);
    };
    match menu_groups(ui.ctx()) {
        MenuGroups::Boxes => {
            egui::Frame::group(ui.style()).show(ui, fill);
        }
        MenuGroups::Lines => {
            if n > 0 {
                ui.add(egui::Separator::default().spacing(ui.spacing().item_spacing.y * 2.0));
            }
            fill(ui);
        }
    }
}

/// The frame of a panel inside a page, form or window: no second margin at its sides (its
/// parent has one) and no fill of its own, so its edges line up with what is above it.
pub(super) fn nested() -> egui::Frame {
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(0, 2))
}
