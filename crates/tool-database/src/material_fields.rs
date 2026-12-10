//! The Materials Library's cutting fields: a material's surface speed, chip factor and cutting
//! energy (each its own, or its class's shown greyed until typed), and a class's defaults at
//! its softest and hardest. Shared by the Materials Library window and the Feeds and Speeds
//! settings page.

use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::feeds_speeds::MaterialCut;
use powerwhittle_core::material_library::{ClassDefaults, Material};

/// A value the material may give or leave to its class: its own in the box, else the class's
/// (`from_class`) shown in it and greyed; typing keeps it as its own, and ↺ hands it back to
/// the class. Whether it changed.
fn own_or_class(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut Option<f64>,
    from_class: f64,
    (speed, decimals, suffix): (f64, usize, &str),
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let mut shown = value.unwrap_or(from_class);
        let field = Number::new(&mut shown)
            .speed(speed)
            .range(0.0..=f64::MAX)
            .max_decimals(decimals)
            .suffix(suffix)
            .name(name);
        let response = if value.is_some() {
            ui.add(field)
        } else {
            ui.scope(|ui| {
                ui.visuals_mut().override_text_color = Some(ui.visuals().weak_text_color());
                ui.add(field)
            })
            .inner
        };
        if response.changed() {
            *value = Some(shown);
            changed = true;
        }
        if value.is_some() {
            if ui
                .small_button("↺")
                .on_hover_hint(powerwhittle_i18n::t!("Use the class's default"))
                .clicked()
            {
                *value = None;
                changed = true;
            }
        } else {
            ui.weak(powerwhittle_i18n::t!("from its class"));
        }
    });
    changed
}

fn speed_name(ui: &mut egui::Ui) {
    ui.label(powerwhittle_i18n::t!("Surface speed"))
        .on_hover_hint(powerwhittle_i18n::t!(
            "How fast the bit's edge moves through it, feet per minute: it sets the spindle \
             speed for each bit size. Left to its class, it is placed between the class's \
             softest and hardest by its hardness"
        ));
}

fn speed_field(ui: &mut egui::Ui, m: &mut Material, cut: Option<&MaterialCut>) {
    let sfm = cut.map_or(0.0, |c| c.sfm);
    own_or_class(ui, "Surface speed", &mut m.sfm, sfm, (5.0, 0, " ft/min"));
}

fn factor_name(ui: &mut egui::Ui) {
    ui.label(powerwhittle_i18n::t!("Chip factor"))
        .on_hover_hint(powerwhittle_i18n::t!(
            "What each bit's target chip load is multiplied by for this material: 1 for wood, \
             less for metals (a thinner chip), more for foam"
        ));
}

fn factor_field(ui: &mut egui::Ui, m: &mut Material) {
    ui.add(
        Number::new(&mut m.chip_factor)
            .speed(0.01)
            .range(0.05..=5.0)
            .max_decimals(2)
            .prefix("× ")
            .name("Chip factor"),
    );
}

fn energy_name(ui: &mut egui::Ui) {
    ui.label(powerwhittle_i18n::t!("Cutting energy"))
        .on_hover_hint(powerwhittle_i18n::t!(
            "The energy to cut away a cubic millimetre, J/mm³: how much spindle power a cut \
             needs. Only matters when the spindle is small for the cut, which is rare in wood"
        ));
}

fn energy_field(ui: &mut egui::Ui, m: &mut Material, cut: Option<&MaterialCut>) {
    let energy = cut.map_or(0.0, |c| c.energy);
    own_or_class(
        ui,
        "Cutting energy",
        &mut m.energy,
        energy,
        (0.001, 3, " J/mm³"),
    );
}

/// A material's surface speed, chip factor and cutting energy, as rows of a two-column grid;
/// `cut` is what it cuts as now (its class's values where it gives none).
pub fn cutting_fields(ui: &mut egui::Ui, m: &mut Material, cut: Option<&MaterialCut>) {
    speed_name(ui);
    speed_field(ui, m, cut);
    ui.end_row();
    factor_name(ui);
    factor_field(ui, m);
    ui.end_row();
    energy_name(ui);
    energy_field(ui, m, cut);
    ui.end_row();
}

/// The headings of [`cutting_cells`], three cells of a table's first row.
pub fn headings(ui: &mut egui::Ui) {
    speed_name(ui);
    factor_name(ui);
    energy_name(ui);
}

/// The same fields as [`cutting_fields`], as three cells of the material's row in a table.
pub fn cutting_cells(ui: &mut egui::Ui, m: &mut Material, cut: Option<&MaterialCut>) {
    speed_field(ui, m, cut);
    factor_field(ui, m);
    energy_field(ui, m, cut);
}

/// A class's defaults: surface speed and cutting energy at its softest and hardest.
pub fn class_defaults(ui: &mut egui::Ui, d: &mut ClassDefaults) {
    ui.strong(powerwhittle_i18n::t!("Class defaults"))
        .on_hover_hint(powerwhittle_i18n::t!(
            "For its materials that give no surface speed or cutting energy of their own: \
             each is placed between the softest and hardest values by its hardness. The \
             starter numbers are samples that lean slow; change them to suit your bits"
        ));
    egui::Grid::new(("class_defaults", d.class))
        .num_columns(3)
        .show(ui, |ui| {
            ui.label("");
            ui.label(powerwhittle_i18n::t!("Softest"));
            ui.label(powerwhittle_i18n::t!("Hardest"));
            ui.end_row();
            ui.label(powerwhittle_i18n::t!("Surface speed"));
            for (end, v) in ["softest", "hardest"].into_iter().zip(&mut d.sfm) {
                ui.add(
                    Number::new(v)
                        .speed(5.0)
                        .range(1.0..=f64::MAX)
                        .max_decimals(0)
                        .suffix(" ft/min")
                        .name(format!("Surface speed {end}")),
                );
            }
            ui.end_row();
            ui.label(powerwhittle_i18n::t!("Cutting energy"));
            for (end, v) in ["softest", "hardest"].into_iter().zip(&mut d.energy) {
                ui.add(
                    Number::new(v)
                        .speed(0.001)
                        .range(0.0..=f64::MAX)
                        .max_decimals(3)
                        .suffix(" J/mm³")
                        .name(format!("Cutting energy {end}")),
                );
            }
            ui.end_row();
        });
}
