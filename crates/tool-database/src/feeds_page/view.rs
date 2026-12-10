//! How the Feeds and Speeds page is drawn: the tester first, as it needs no knowledge of the
//! numbers under it, then the materials, the class's defaults, the bit and the machine.

use super::{Chips, FeedsPage, Spindle, Tested, words};
use crate::material_fields;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::document::Units;
use powerwhittle_core::feeds_speeds::{HP_PER_KW, Pick, SpindleLimits, band};
use powerwhittle_core::material_class::MaterialClass;
use powerwhittle_core::toolpath::ToolDatabase;
use powerwhittle_i18n::tr;

/// What the page is drawn from besides its own changes.
pub struct Look<'a> {
    pub tools: &'a ToolDatabase,
    /// The active machine's limits as they are, and its name when there is one.
    pub limits: SpindleLimits,
    pub machine: Option<&'a str>,
    /// The job's units, for feeds and depths.
    pub units: Units,
    /// The Bit Library, Materials Library or Machine Configuration is open with a copy of
    /// its own: the page waits, so neither undoes the other.
    pub blocked: bool,
}

/// The chart's bar length and height, in rows of the theme's interactive height.
const BAR_ROWS: f32 = 10.0;
const BAR_HEIGHT: f32 = 0.6;

/// Draws the page.
pub fn show(ui: &mut egui::Ui, page: &mut FeedsPage, look: &Look) {
    look.machine
        .unwrap_or_default()
        .clone_into(&mut page.machine);
    ui.label(tr!("feeds-page-intro"));
    if look.blocked {
        ui.colored_label(ui.visuals().warn_fg_color, tr!("feeds-page-blocked"));
    }
    ui.add_enabled_ui(!look.blocked, |ui| {
        heading(ui, &tr!("feeds-try"), &tr!("feeds-try.tooltip"));
        tester(ui, page, look);
        heading(ui, &tr!("feeds-materials"), &tr!("feeds-materials.tooltip"));
        classes(ui, page, look.units);
        super::zone_view::show(ui, page, look);
        chart(ui, page, look);
        egui::CollapsingHeader::new(tr!("feeds-numbers"))
            .id_salt("feeds_numbers")
            .default_open(page.numbers)
            .show(ui, |ui| {
                // sideways too, in a narrow window
                egui::ScrollArea::horizontal()
                    .id_salt("feeds_table")
                    .show(ui, |ui| table(ui, page, look.units));
            });
        new_material(ui, page);
        material_fields::class_defaults(ui, page.library.defaults_mut(page.class), look.units);
        margin(ui, page);
        heading(ui, &tr!("feeds-bit"), &tr!("feeds-bit.tooltip"));
        bit(ui, page, look);
        heading(ui, &tr!("feeds-machine"), &tr!("feeds-machine.tooltip"));
        machine(ui, page, look);
    });
}

fn heading(ui: &mut egui::Ui, text: &str, hint: &str) {
    ui.separator();
    ui.strong(text).on_hover_hint(hint);
}

/// The tester: a bit, a material and a cut depth, and what a toolpath would get.
fn tester(ui: &mut egui::Ui, page: &mut FeedsPage, look: &Look) {
    egui::Grid::new("feeds_tester")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label(tr!("feeds-try-bit"));
            egui::ComboBox::from_id_salt("feeds_bit")
                .selected_text(page.bit.clone())
                .show_ui(ui, |ui| {
                    for tool in look.tools.my_tools() {
                        ui.selectable_value(&mut page.bit, tool.name.clone(), &tool.name);
                    }
                });
            ui.end_row();
            ui.label(tr!("feeds-try-material"));
            material_choice(ui, page);
            ui.end_row();
            ui.label(tr!("feeds-try-depth"))
                .on_hover_hint(tr!("feeds-try-depth.tooltip"));
            let mut depth = page.cut_depth / look.units.per();
            let field = Number::new(&mut depth)
                .speed(0.1)
                .range(0.0..=f64::MAX)
                .max_decimals(3)
                .suffix(format!(" {}", look.units.suffix()))
                .name(tr!("feeds-try-depth"));
            if ui.add(field).changed() {
                page.cut_depth = depth * look.units.per();
            }
            ui.end_row();
            ui.label(tr!("feeds-try-stepover"))
                .on_hover_hint(tr!("feeds-try-stepover.tooltip"));
            let mut percent = page.stepover * 100.0;
            let field = Number::new(&mut percent)
                .speed(1.0)
                .range(1.0..=100.0)
                .max_decimals(1)
                .suffix(" %")
                .name(tr!("feeds-try-stepover"));
            if ui.add(field).changed() {
                page.stepover = percent / 100.0;
            }
            ui.end_row();
        });
    match page.test(look.tools, look.limits) {
        Some(tested) => result(ui, &tested, look.units),
        None => {
            ui.weak(tr!("feeds-try-no-bit"));
        }
    }
}

/// The tester's material: none, a whole class, or one material.
fn material_choice(ui: &mut egui::Ui, page: &mut FeedsPage) {
    let shown = match &page.pick {
        Pick::None => tr!("feeds-try-none"),
        Pick::Class(class) => tr!("feeds-try-class", class = class.name().to_owned()),
        Pick::Materials(names) => names.join(", "),
    };
    egui::ComboBox::from_id_salt("feeds_material")
        .selected_text(shown)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut page.pick, Pick::None, tr!("feeds-try-none"));
            for class in MaterialClass::ALL {
                ui.separator();
                let all = tr!("feeds-try-class", class = class.name().to_owned());
                ui.selectable_value(&mut page.pick, Pick::Class(class), all);
                for m in page.library.in_class(class) {
                    let pick = Pick::Materials(vec![m.name.clone()]);
                    ui.selectable_value(&mut page.pick, pick, &m.name);
                }
            }
        });
}

/// What the tester's bit gets: the numbers, where they came from and what limited them.
fn result(ui: &mut egui::Ui, tested: &Tested, units: Units) {
    let line = words::source_line(&tested.source);
    if tested.source.unsure() {
        ui.colored_label(ui.visuals().warn_fg_color, line);
    } else {
        ui.label(line);
    }
    let tool = &tested.tool;
    egui::Grid::new("feeds_result")
        .num_columns(2)
        .show(ui, |ui| {
            let mut row = |name: String, value: String| {
                ui.label(name);
                ui.strong(value);
                ui.end_row();
            };
            row(tr!("feeds-result-feed"), units.feed(tool.feed_rate, 0));
            row(
                tr!("feeds-result-speed"),
                format!("{:.0} rpm", tool.spindle_speed),
            );
            row(tr!("feeds-result-plunge"), units.feed(tool.plunge_rate, 0));
            row(tr!("feeds-result-depth"), units.length(tool.pass_depth, 2));
            if let Some(passes) = tested.why.passes {
                row(tr!("feeds-result-passes"), passes.to_string());
            }
            row(
                tr!("feeds-result-chip"),
                words::chip_load(tested.why.chip_load, units),
            );
            if let Some(power) = tested.why.power {
                row(
                    tr!("feeds-result-power"),
                    tr!(
                        "feeds-result-power-of",
                        needed = format!("{:.0}", power.needed),
                        available = format!("{:.0}", power.available)
                    ),
                );
            }
        });
    for limit in &tested.why.limits {
        ui.weak(format!("• {}", words::limit_line(limit, units)));
    }
}

/// The four classes, one listed at a time.
fn classes(ui: &mut egui::Ui, page: &mut FeedsPage, units: Units) {
    ui.horizontal_wrapped(|ui| {
        for class in MaterialClass::ALL {
            ui.selectable_value(&mut page.class, class, class.name())
                .on_hover_hint(class.scale(units));
        }
    });
}

/// How fast the tester's bit cuts each of the class's materials; a click tries one.
fn chart(ui: &mut egui::Ui, page: &mut FeedsPage, look: &Look) {
    let bars = page.chart(look.tools, look.limits);
    let most = bars.iter().map(|(_, feed)| *feed).fold(0.0, f64::max);
    if most <= 0.0 {
        return;
    }
    ui.label(tr!("feeds-chart", bit = page.bit.clone()))
        .on_hover_hint(tr!("feeds-chart.tooltip"));
    if page.held_by_spindle(look.tools, look.limits) {
        ui.weak(tr!("feeds-chart-held"));
    }
    let row = ui.spacing().interact_size.y;
    let tried = match &page.pick {
        Pick::Materials(names) if names.len() == 1 => names[0].clone(),
        _ => String::new(),
    };
    egui::Grid::new(("feeds_chart", page.class))
        .num_columns(3)
        .show(ui, |ui| {
            for (name, feed) in bars {
                let picked = name.eq_ignore_ascii_case(&tried);
                let mut clicked = ui.selectable_label(picked, &name).clicked();
                let size = egui::vec2(row * BAR_ROWS, row * BAR_HEIGHT);
                let (rect, bar) = ui.allocate_exact_size(size, egui::Sense::click());
                clicked |= bar.clicked();
                #[expect(clippy::cast_possible_truncation, reason = "a share, 0 to 1")]
                let share = (feed / most) as f32;
                let mut filled = rect;
                filled.set_width(rect.width() * share);
                let visuals = ui.visuals();
                let colour = if picked {
                    visuals.selection.bg_fill
                } else {
                    visuals.widgets.active.bg_fill
                };
                ui.painter()
                    .rect_filled(rect, 2.0, visuals.extreme_bg_color);
                ui.painter().rect_filled(filled, 2.0, colour);
                ui.label(look.units.feed(feed, 0));
                ui.end_row();
                if clicked {
                    page.pick = Pick::Materials(vec![name]);
                }
            }
        });
}

/// The class's materials and their numbers, softest first.
fn table(ui: &mut egui::Ui, page: &mut FeedsPage, units: Units) {
    let order: Vec<String> = page
        .library
        .in_class(page.class)
        .iter()
        .map(|m| m.name.clone())
        .collect();
    egui::Grid::new(("feeds_table", page.class))
        .num_columns(5)
        .striped(true)
        .show(ui, |ui| {
            ui.label(tr!("feeds-try-material"));
            ui.label(tr!(
                "feeds-table-hardness",
                scale = page.class.scale(units).to_owned()
            ))
            .on_hover_hint(tr!("feeds-table-hardness.tooltip"));
            material_fields::headings(ui);
            ui.end_row();
            for name in order {
                let cut = page.library.cut(&name);
                let Some(m) = page.library.materials.iter_mut().find(|m| m.name == name) else {
                    continue;
                };
                ui.label(&m.name);
                // its own id: a new hardness can move the row, and a drag must go with it
                ui.push_id(&name, |ui| {
                    let label = tr!("feeds-field-hardness", material = name.clone());
                    material_fields::hardness_field(ui, m, units, &label);
                });
                material_fields::cutting_cells(ui, m, cut.as_ref(), units);
                ui.end_row();
            }
        });
}

/// A material of the user's own, added to the class listed.
fn new_material(ui: &mut egui::Ui, page: &mut FeedsPage) {
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut page.new_material).hint_text(tr!("feeds-new-name")));
        let name = page.new_material.trim().to_owned();
        let taken = page.library.get(&name).is_some();
        let add = ui
            .add_enabled(
                !name.is_empty() && !taken,
                egui::Button::new(tr!("feeds-new-add", class = page.class.name().to_owned())),
            )
            .on_hover_hint(tr!("feeds-new-add.tooltip"));
        if add.clicked() && page.library.add_custom(&name, page.class).is_ok() {
            page.new_material.clear();
        }
        if taken {
            ui.weak(tr!("feeds-new-taken", material = name));
        }
    });
}

/// The share the spindle speed is lowered by at the end.
fn margin(ui: &mut egui::Ui, page: &mut FeedsPage) {
    ui.horizontal(|ui| {
        ui.label(tr!("feeds-margin"))
            .on_hover_hint(tr!("feeds-margin.tooltip"));
        let mut percent = page.library.rpm_margin * 100.0;
        let field = Number::new(&mut percent)
            .speed(0.1)
            .range(0.0..=50.0)
            .max_decimals(1)
            .suffix(" %")
            .name(tr!("feeds-margin"));
        if ui.add(field).changed() {
            page.library.rpm_margin = percent / 100.0;
        }
    });
}

/// The tester's bit's chip loads.
fn bit(ui: &mut egui::Ui, page: &mut FeedsPage, look: &Look) {
    let Some(tool) = page.tool(look.tools) else {
        ui.weak(tr!("feeds-try-no-bit"));
        return;
    };
    let cut = tool.bit_cut();
    if !cut.mills {
        ui.weak(tr!("feeds-source-not-by-material"));
        return;
    }
    ui.label(&tool.name);
    let mut chips: Chips = [tool.chip_target, tool.chip_min, tool.chip_max];
    let before = chips;
    let (least, most) = band(&cut, 1.0);
    crate::manager::chip_fields(ui, &mut chips, look.units, [cut.chip_target, least, most]);
    if chips.map(f64::to_bits) != before.map(f64::to_bits) {
        page.set_bit_chips(look.tools, chips);
    }
}

/// The active machine's spindle.
fn machine(ui: &mut egui::Ui, page: &mut FeedsPage, look: &Look) {
    let Some(name) = look.machine else {
        ui.weak(tr!("feeds-machine-none"));
        return;
    };
    ui.label(name);
    let mut spindle = Spindle::of(page.limits(look.limits));
    let before = spindle;
    egui::Grid::new("feeds_machine")
        .num_columns(3)
        .show(ui, |ui| {
            let mut row = |name: String, value: &mut f64, speed: f64, places: usize, unit: &str| {
                ui.label(&name);
                ui.add(
                    Number::new(value)
                        .speed(speed)
                        .range(0.0..=f64::MAX)
                        .max_decimals(places)
                        .suffix(unit)
                        .name(name),
                );
                if unit == " kW" {
                    let hp = format!("{:.2}", *value * HP_PER_KW);
                    ui.weak(tr!("machines-spindle-hp", hp = hp));
                }
                ui.end_row();
            };
            row(
                tr!("feeds-machine-slowest"),
                &mut spindle.min_rpm,
                100.0,
                0,
                " rpm",
            );
            row(
                tr!("feeds-machine-fastest"),
                &mut spindle.max_rpm,
                100.0,
                0,
                " rpm",
            );
            row(
                tr!("feeds-machine-power"),
                &mut spindle.power_kw,
                0.05,
                2,
                " kW",
            );
            row(
                tr!("feeds-machine-rated"),
                &mut spindle.rated_rpm,
                100.0,
                0,
                " rpm",
            );
        });
    if spindle != before {
        page.set_spindle(look.limits, spindle);
    }
}
