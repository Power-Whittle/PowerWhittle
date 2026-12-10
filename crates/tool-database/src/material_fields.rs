//! The Materials Library's cutting fields: a material's hardness, surface speed, chip factor
//! and cutting energy (the last three its own, or its class's shown greyed until typed), and a
//! class's defaults at its softest and hardest. Shared by the Materials Library window and the
//! Feeds and Speeds settings page. Everything is kept in one unit and shown in the job's.

use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::document::Units;
use powerwhittle_core::feeds_speeds::MaterialCut;
use powerwhittle_core::material_library::{ClassDefaults, Material};

/// How a value is shown and typed.
struct Shown {
    /// What is kept in one of the unit shown.
    per: f64,
    unit: String,
    decimals: usize,
    /// How much an arrow adds, and a point of dragging.
    step: f64,
    drag: f64,
}

impl Shown {
    /// A surface speed, kept in ft/min.
    fn surface_speed(units: Units) -> Self {
        let (step, drag) = match units {
            Units::Mm => (5.0, 1.0),
            Units::Inch => (10.0, 5.0),
        };
        Self {
            per: units.surface_speed_per(),
            unit: format!(" {}", units.surface_speed_suffix()),
            decimals: 0,
            step,
            drag,
        }
    }

    /// A cutting energy: J/mm³ in either units.
    fn energy() -> Self {
        Self {
            per: 1.0,
            unit: " J/mm³".into(),
            decimals: 3,
            step: 0.005,
            drag: 0.001,
        }
    }

    /// The box for `value`, at least `least` (both as kept). It is written back only when it
    /// is changed, so looking at it in other units never rounds it.
    fn field(&self, ui: &mut egui::Ui, value: &mut f64, least: f64, name: &str) -> bool {
        let before = *value / self.per;
        let mut shown = before;
        let field = Number::new(&mut shown)
            .speed(self.drag)
            .step(self.step)
            .range(least / self.per..=f64::MAX)
            .max_decimals(self.decimals)
            .suffix(self.unit.clone())
            .name(name);
        let changed = ui.add(field).changed() && reads_differently(before, shown, self.decimals);
        if changed {
            *value = shown * self.per;
        }
        changed
    }
}

/// Whether `now` is another number than `before` as shown to `decimals` places. Clicking in a
/// box and out again hands back the number as shown, rounded: not a change.
fn reads_differently(before: f64, now: f64, decimals: usize) -> bool {
    let half = 0.5 * 0.1_f64.powi(i32::try_from(decimals).unwrap_or(i32::MAX));
    (now - before).abs() > half * (1.0 + 1e-6)
}

/// A material's hardness, on its class's scale as `units` show it.
pub fn hardness_field(ui: &mut egui::Ui, m: &mut Material, units: Units, name: &str) {
    let per = m.class.hardness_per(units);
    let before = m.hardness / per;
    let mut shown = before;
    let converted = (per - 1.0).abs() > f64::EPSILON;
    let mut field = Number::new(&mut shown).range(0.0..=f64::MAX).name(name);
    if converted {
        field = field.max_decimals(0).step(50.0).speed(10.0);
    }
    if ui.add(field).changed() && (!converted || reads_differently(before, shown, 0)) {
        m.hardness = shown * per;
    }
}

/// A value the material may give or leave to its class: its own in the box, else the class's
/// (`from_class`) shown in it and greyed; typing keeps it as its own, and ↺ hands it back to
/// the class. Whether it changed.
fn own_or_class(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut Option<f64>,
    from_class: f64,
    shown: &Shown,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let mut now = value.unwrap_or(from_class);
        let typed = if value.is_some() {
            shown.field(ui, &mut now, 0.0, name)
        } else {
            ui.scope(|ui| {
                ui.visuals_mut().override_text_color = Some(ui.visuals().weak_text_color());
                shown.field(ui, &mut now, 0.0, name)
            })
            .inner
        };
        if typed {
            *value = Some(now);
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
            "How fast the bit's edge moves through it: it sets the spindle \
             speed for each bit size. Left to its class, it is placed between the class's \
             softest and hardest by its hardness"
        ));
}

fn speed_field(ui: &mut egui::Ui, m: &mut Material, cut: Option<&MaterialCut>, units: Units) {
    let sfm = cut.map_or(0.0, |c| c.sfm);
    let shown = Shown::surface_speed(units);
    own_or_class(ui, "Surface speed", &mut m.sfm, sfm, &shown);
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
        &Shown::energy(),
    );
}

/// A material's surface speed, chip factor and cutting energy, as rows of a two-column grid;
/// `cut` is what it cuts as now (its class's values where it gives none).
pub fn cutting_fields(
    ui: &mut egui::Ui,
    m: &mut Material,
    cut: Option<&MaterialCut>,
    units: Units,
) {
    speed_name(ui);
    speed_field(ui, m, cut, units);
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
pub fn cutting_cells(ui: &mut egui::Ui, m: &mut Material, cut: Option<&MaterialCut>, units: Units) {
    speed_field(ui, m, cut, units);
    factor_field(ui, m);
    energy_field(ui, m, cut);
}

/// A class's defaults: surface speed and cutting energy at its softest and hardest.
pub fn class_defaults(ui: &mut egui::Ui, d: &mut ClassDefaults, units: Units) {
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
                let name = format!("Surface speed {end}");
                Shown::surface_speed(units).field(ui, v, 1.0, &name);
            }
            ui.end_row();
            ui.label(powerwhittle_i18n::t!("Cutting energy"));
            for (end, v) in ["softest", "hardest"].into_iter().zip(&mut d.energy) {
                let name = format!("Cutting energy {end}");
                Shown::energy().field(ui, v, 0.0, &name);
            }
            ui.end_row();
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::material_class::MaterialClass;

    /// What `draw`'s first box holds after a click in it, `typed` and Enter.
    fn type_in(typed: &str, mut draw: impl FnMut(&mut egui::Ui)) {
        let ctx = egui::Context::default();
        let at = egui::pos2(20.0, 12.0);
        let click = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![],
            vec![egui::Event::PointerMoved(at)],
            vec![click(true)],
            vec![click(false)],
            vec![],
            vec![egui::Event::Text(typed.into())],
            vec![enter],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                events,
                ..egui::RawInput::default()
            };
            let mut out = ctx.run_ui(input, &mut draw);
            out.textures_delta.clear();
        }
    }

    #[test]
    fn a_surface_speed_typed_in_either_unit_is_kept_in_one() {
        for (units, kept) in [(Units::Mm, 300.0 / 0.3048), (Units::Inch, 300.0)] {
            let mut sfm = 900.0;
            type_in("300", |ui| {
                Shown::surface_speed(units).field(ui, &mut sfm, 0.0, "Surface speed");
            });
            assert!((sfm - kept).abs() < 1e-6, "{units:?}: {sfm}");
        }
    }

    #[test]
    fn a_woods_hardness_typed_in_newtons_is_kept_in_pounds() {
        for (units, kept) in [(Units::Mm, 1349.0), (Units::Inch, 6000.0)] {
            let mut m = Material::custom("Osage", MaterialClass::Wood);
            m.hardness = 1450.0;
            type_in("6000", |ui| hardness_field(ui, &mut m, units, "Hardness"));
            assert!((m.hardness - kept).abs() < 0.5, "{units:?}: {}", m.hardness);
        }
    }

    #[test]
    fn clicking_in_a_box_and_out_again_rounds_nothing() {
        for units in [Units::Mm, Units::Inch] {
            let mut sfm = 1003.7;
            type_in("", |ui| {
                Shown::surface_speed(units).field(ui, &mut sfm, 0.0, "Surface speed");
            });
            assert!((sfm - 1003.7).abs() < 1e-9, "{units:?}: {sfm}");
            let mut own = None;
            type_in("", |ui| {
                let shown = Shown::surface_speed(units);
                own_or_class(ui, "Surface speed", &mut own, 1003.7, &shown);
            });
            assert_eq!(own, None, "{units:?}: still its class's");
            let mut m = Material::custom("Osage", MaterialClass::Wood);
            m.hardness = 1453.21;
            type_in("", |ui| hardness_field(ui, &mut m, units, "Hardness"));
            assert!((m.hardness - 1453.21).abs() < 1e-9, "{units:?}: {m:?}");
        }
    }

    #[test]
    fn looking_in_either_unit_rounds_nothing() {
        let before = ClassDefaults {
            class: MaterialClass::Wood,
            sfm: [1003.7, 811.3],
            energy: [0.0123, 0.0456],
        };
        let mut d = before;
        let mut m = Material::custom("Osage", MaterialClass::Wood);
        (m.hardness, m.sfm) = (1453.21, Some(903.3));
        let kept = m.clone();
        for units in [Units::Mm, Units::Inch, Units::Mm] {
            type_in("", |ui| {
                ui.add_space(60.0);
                class_defaults(ui, &mut d, units);
                cutting_fields(ui, &mut m, None, units);
                hardness_field(ui, &mut m, units, "Hardness");
            });
        }
        assert!(d == before && m == kept);
    }
}
