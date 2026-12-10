//! The Bit Library's Chip Load section: the chip load a bit is made for and the band it may
//! cut in, what feeds and speeds by material start from, and its cut-result nudges.

use super::{HoverHint, INCH, Number, Tool, Units, egui};

/// A chip load in the bit's units, kept in mm: 0 reads as not set (`taken` shown beside it).
fn chip(ui: &mut egui::Ui, name: &str, value: &mut f64, units: Units, taken: f64) -> bool {
    let (per, unit, places) = if units == Units::Inch {
        (INCH, " in", 4)
    } else {
        (1.0, " mm", 3)
    };
    let mut shown = *value / per;
    let changed = ui
        .add(
            Number::new(&mut shown)
                .speed(0.0005)
                .range(0.0..=f64::MAX)
                .max_decimals(places)
                .suffix(unit)
                .name(name),
        )
        .changed();
    if changed {
        *value = shown * per;
    }
    if *value <= 0.0 && taken > 0.0 {
        ui.weak(powerwhittle_i18n::tr!(
            "tool-database-taken-as",
            shown = format!("{:.places$}{unit}", taken / per)
        ));
    }
    changed
}

/// The bit's target chip load, its band, and its nudges by material with Undo.
pub(super) fn chip_load(ui: &mut egui::Ui, tool: &mut Tool) {
    let cut = tool.bit_cut();
    let (least, most) = powerwhittle_core::feeds_speeds::band(&cut, 1.0);
    ui.weak(powerwhittle_i18n::t!(
        "How thick a chip each flute takes: the bit maker's figure. Feeds by material start \
         from it for every material, so one number serves them all"
    ));
    let mut chips = [tool.chip_target, tool.chip_min, tool.chip_max];
    chip_fields(ui, &mut chips, tool.units, [cut.chip_target, least, most]);
    [tool.chip_target, tool.chip_min, tool.chip_max] = chips;
    nudges(ui, tool);
}

/// A bit's chip loads (target, thinnest and thickest, mm), `taken` being what each is taken
/// as while not set. Also on the Feeds and Speeds settings page.
pub(crate) fn chip_fields(
    ui: &mut egui::Ui,
    [target, least, most]: &mut [f64; 3],
    units: Units,
    taken: [f64; 3],
) {
    egui::Grid::new("tool_chip_load")
        .num_columns(3)
        .show(ui, |ui| {
            ui.label(powerwhittle_i18n::t!("Target"))
                .on_hover_hint(powerwhittle_i18n::t!(
                    "The chip load the bit is made for, from its maker's chart for wood. Not set: \
                 what its own feed and spindle speed give"
                ));
            chip(ui, "Target chip load", target, units, taken[0]);
            ui.end_row();
            ui.label(powerwhittle_i18n::t!("Thinnest"))
                .on_hover_hint(powerwhittle_i18n::t!(
                    "The thinnest chip it may cut: thinner rubs and burns rather than cuts. Not \
                 set: half the target"
                ));
            chip(ui, "Thinnest chip load", least, units, taken[1]);
            ui.end_row();
            ui.label(powerwhittle_i18n::t!("Thickest"))
                .on_hover_hint(powerwhittle_i18n::t!(
                    "The thickest chip it may cut: thicker strains or breaks the bit. Not set: \
                 one and a half times the target"
                ));
            chip(ui, "Thickest chip load", most, units, taken[2]);
            ui.end_row();
        });
}

/// The bit's nudges from cut results, each with its last result and Undo.
fn nudges(ui: &mut egui::Ui, tool: &mut Tool) {
    if tool.nudges.is_empty() {
        return;
    }
    ui.separator();
    ui.label(powerwhittle_i18n::t!("Adjusted from cut results"))
        .on_hover_hint(powerwhittle_i18n::t!(
            "Each material's chip load for this bit, raised for burn marks or dust and lowered \
             for chatter, tear-out or bogging. Undo takes back the last result"
        ));
    for n in &mut tool.nudges {
        ui.horizontal(|ui| {
            let percent = (n.factor - 1.0) * 100.0;
            ui.label(powerwhittle_i18n::tr!(
                "tool-database-nudge",
                material = n.material.clone(),
                percent = format!("{percent:+.0}%")
            ));
            if n.proven {
                ui.weak(powerwhittle_i18n::t!("proven"));
            }
            if ui
                .add_enabled(
                    !n.history.is_empty(),
                    egui::Button::new(powerwhittle_i18n::t!("Undo")).small(),
                )
                .on_hover_hint(powerwhittle_i18n::t!("Take back the last cut result"))
                .clicked()
            {
                n.undo();
            }
        });
    }
    // a nudge back at nothing, with nothing to undo, is gone
    tool.nudges
        .retain(|n| !n.history.is_empty() || (n.factor - 1.0).abs() > 1e-9 || n.proven);
}
