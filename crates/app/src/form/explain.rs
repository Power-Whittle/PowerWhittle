//! Settings explained where they are: while a form is drawn [`explained`], each setting's
//! explanation (its doc comment, otherwise only a tooltip) is written small under its name,
//! and the settings named new get a New badge. The Options window and the New Settings
//! window draw their pages so; a tool's form, read while working, keeps them as tooltips.

use eframe::egui;
use std::sync::Arc;

/// What the form drawn now explains: the keys of its settings to mark new.
#[derive(Clone, Default)]
pub(super) struct Explaining {
    pub new: Arc<Vec<String>>,
}

fn id() -> egui::Id {
    egui::Id::unique("form_explaining")
}

/// Draws `draw` with every setting's explanation under its name, and a New badge on those
/// keyed in `new`.
pub fn explained<R>(
    ui: &mut egui::Ui,
    new: Vec<String>,
    draw: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let ctx = ui.ctx().clone();
    let before = ctx.data(|d| d.get_temp::<Explaining>(id()));
    ctx.data_mut(|d| d.insert_temp(id(), Explaining { new: Arc::new(new) }));
    let out = draw(ui);
    ctx.data_mut(|d| match before {
        Some(b) => {
            d.insert_temp(id(), b);
        }
        None => {
            d.remove::<Explaining>(id());
        }
    });
    out
}

/// Whether the form drawn now explains its settings, and which are new.
fn explaining(ctx: &egui::Context) -> Option<Explaining> {
    ctx.data(|d| d.get_temp::<Explaining>(id()))
}

/// A setting's name as `name` draws it; while [`explained`], New after it when the setting
/// `key` is new, and its `help` under it, wrapped to `width`.
pub(super) fn name_column(
    ui: &mut egui::Ui,
    key: &str,
    help: Option<&str>,
    width: f32,
    name: impl FnOnce(&mut egui::Ui),
) {
    let explaining = explaining(ui.ctx());
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            name(ui);
            if explaining
                .as_ref()
                .is_some_and(|e| e.new.iter().any(|k| k == key))
            {
                new_badge(ui);
            }
        });
        if explaining.is_some()
            && let Some(help) = help
        {
            under_name(ui, help, width);
        }
    });
}

/// A setting's explanation, small and quiet, wrapped to `width`.
fn under_name(ui: &mut egui::Ui, help: &str, width: f32) {
    ui.scope(|ui| {
        ui.set_max_width(width);
        // a little smaller than the name and quieter, so the names lead the eye, yet dark
        // enough to read with ease
        let size = egui::TextStyle::Body.resolve(ui.style()).size * 0.9;
        let visuals = ui.visuals();
        let colour = visuals
            .text_color()
            .lerp_to_gamma(visuals.weak_text_color(), 0.45);
        let words = egui::RichText::new(super::inputs::flowed(help))
            .size(size)
            .color(colour);
        ui.add(egui::Label::new(words).wrap());
    });
}

/// The New badge after a setting's name.
fn new_badge(ui: &mut egui::Ui) {
    let text = egui::RichText::new(powerwhittle_i18n::tr!("options-new"))
        .small()
        .strong()
        .color(egui::Color32::WHITE);
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(0xb0, 0x18, 0x7e))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| ui.label(text));
}
