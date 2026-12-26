//! Machine Configuration's Fourth axis: None, Rotary (A) or Knife (C), one at most; both
//! grayed out on standard GRBL with a "Why grayed out?" link; and the knife axis's own setup:
//! which way the blade faces at C=0 (picked on a picture), which way C turns, and when it
//! unwinds.

use super::{Library, Machine, Number, egui};
use crate::machine::{FourthAxis, NO_A_AXIS, NO_KNIFE_AXIS};
use powerwhittle_bug_report::hint::HoverHint;

/// Whether the "Why grayed out?" text is showing, kept in egui's memory.
fn why_id() -> egui::Id {
    egui::Id::unique("machine_fourth_axis_why")
}

/// Set when Knife (C) is picked, so its setup opens to ask about the blade.
fn just_picked_id() -> egui::Id {
    egui::Id::unique("machine_knife_just_picked")
}

/// The Fourth axis row of the details grid: its label and choice. Picking Rotary (A) or
/// Knife (C) adds PowerWhittle's matching posts for the machine's posts.
pub(super) fn choice(ui: &mut egui::Ui, machine: &mut Machine, library: &Library) {
    ui.label(powerwhittle_i18n::t!("Fourth axis"))
        .on_hover_hint(powerwhittle_i18n::t!(
            "A 4th axis besides X, Y and Z, if the machine has one: a rotary turning the \
             material, or a knife axis turning a tangential knife. One at most"
        ));
    let can = machine.firmware().has_a_axis();
    let now = machine.fourth_axis();
    ui.horizontal(|ui| {
        let mut picked = now;
        egui::ComboBox::from_id_salt("machine_fourth_axis")
            .selected_text(now.label())
            .show_ui(ui, |ui| {
                for axis in FourthAxis::ALL {
                    let enabled = can || axis == FourthAxis::None;
                    ui.add_enabled_ui(enabled, |ui| {
                        ui.selectable_value(&mut picked, axis, axis.label())
                            .on_hover_hint(axis.hint())
                            .on_disabled_hover_text(powerwhittle_i18n::t!(NO_KNIFE_AXIS));
                    });
                }
            })
            .response
            .on_hover_hint(powerwhittle_i18n::t!(
                "Rotary jobs are saved through a post that turns their side into A; Drag Knife \
                 toolpaths can turn the knife with C. Picking one adds PowerWhittle's posts for it"
            ));
        if !can {
            let why = ui
                .link(powerwhittle_i18n::t!("Why grayed out?"))
                .on_hover_hint(powerwhittle_i18n::t!(NO_KNIFE_AXIS));
            if why.clicked() {
                let showing = ui.data(|d| d.get_temp::<bool>(why_id()).unwrap_or(false));
                ui.data_mut(|d| d.insert_temp(why_id(), !showing));
            }
        }
        if picked != now {
            pick(ui, machine, library, picked);
        }
    });
    ui.end_row();
}

/// Picks `axis`, adding its posts.
fn pick(ui: &egui::Ui, machine: &mut Machine, library: &Library, axis: FourthAxis) {
    machine.set_fourth_axis(axis);
    let names = || -> Vec<String> { library.entries().into_iter().map(|e| e.name).collect() };
    match axis {
        FourthAxis::Rotary => machine.add_rotary_posts(&names()),
        FourthAxis::Knife => {
            machine.add_knife_posts(&names());
            ui.data_mut(|d| d.insert_temp(just_picked_id(), true));
        }
        FourthAxis::None => {}
    }
}

/// Below the details grid (so they wrap to the window): why the 4th axis is grayed out when
/// asked, and a warning for a 4th axis picked before that the firmware can't drive, with a
/// link to the Firmware choice (`find_firmware`).
pub(super) fn notes(ui: &mut egui::Ui, machine: &Machine, find_firmware: &mut bool) {
    let can = machine.firmware().has_a_axis();
    let asked = ui.data(|d| d.get_temp::<bool>(why_id()).unwrap_or(false));
    let picked = machine.fourth_axis() != FourthAxis::None;
    if can || !(asked || picked) {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        if picked {
            let why = if machine.fourth_axis() == FourthAxis::Knife {
                NO_KNIFE_AXIS
            } else {
                NO_A_AXIS
            };
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("⚠ {}", powerwhittle_i18n::t!(why)),
            );
        } else {
            ui.label(powerwhittle_i18n::t!(NO_KNIFE_AXIS));
        }
        if ui
            .link(powerwhittle_i18n::t!("Pick the firmware"))
            .clicked()
        {
            *find_firmware = true;
        }
    });
}

/// Knife axis (C): which way the blade faces at C=0, which way C turns, and when it unwinds.
/// Shown only on a machine with a knife axis its firmware can drive; opened when Knife (C) is
/// first picked, so the blade is asked about.
pub(super) fn knife(ui: &mut egui::Ui, machine: &mut Machine) {
    if !machine.has_knife_axis() {
        return;
    }
    let axis = &mut machine.knife_axis;
    let just_picked = ui.data_mut(|d| d.remove_temp::<bool>(just_picked_id()).unwrap_or(false));
    let summary = format!(
        "{}: {} {}",
        powerwhittle_i18n::t!("Knife axis (C)"),
        powerwhittle_i18n::t!("blade faces"),
        facing(axis.blade_zero)
    );
    egui::CollapsingHeader::new(summary)
        .id_salt("machine_knife_axis")
        .open(just_picked.then_some(true))
        .show(ui, |ui| {
            ui.weak(powerwhittle_i18n::t!(
                "Send the machine to C0, then look down on the knife from above: click the \
                 arrow the blade's cutting edge points along. Then say which way the knife \
                 turns when C goes up"
            ));
            ui.horizontal(|ui| {
                picture(ui, &mut axis.blade_zero, axis.reverse);
                ui.vertical(|ui| {
                    ui.label(powerwhittle_i18n::t!("Blade at C0 faces"));
                    ui.horizontal(|ui| {
                        ui.add(
                            Number::new(&mut axis.blade_zero)
                                .range(-360.0..=360.0)
                                .speed(1.0)
                                .suffix("°")
                                .name("Blade at C0 faces"),
                        )
                        .on_hover_hint(powerwhittle_i18n::t!(
                            "Degrees counterclockwise from +X (right): 0 right, 90 back (+Y), \
                             180 left, 270 front. Use the arrows, or type it for a blade set at \
                             an angle"
                        ));
                    });
                    ui.add_space(6.0);
                    ui.label(powerwhittle_i18n::t!("When C goes up, the knife turns"));
                    ui.radio_value(
                        &mut axis.reverse,
                        false,
                        powerwhittle_i18n::t!("Counterclockwise (seen from above)"),
                    );
                    ui.radio_value(
                        &mut axis.reverse,
                        true,
                        powerwhittle_i18n::t!("Clockwise (seen from above)"),
                    )
                    .on_hover_hint(powerwhittle_i18n::t!(
                        "Reverse direction: try a small move such as G0 C90 with the knife \
                         lifted, and watch which way it turns"
                    ));
                    ui.add_space(6.0);
                    unwind(ui, &mut axis.unwind_after);
                });
            });
        });
}

/// Unwind after: Off, or a number of whole turns.
fn unwind(ui: &mut egui::Ui, turns: &mut u32) {
    ui.horizontal(|ui| {
        let mut on = *turns > 0;
        if ui
            .checkbox(&mut on, powerwhittle_i18n::t!("Unwind after"))
            .on_hover_hint(powerwhittle_i18n::t!(
                "Off: C counts on past a whole turn as the cut goes round, which suits a knife \
                 that turns freely. On: once C has gone this many whole turns one way, it is \
                 turned back while the knife is lifted, so a cable to the knife can't wind up"
            ))
            .changed()
        {
            *turns = u32::from(on);
        }
        if on {
            ui.add(Number::new(turns).range(1..=100).name("Unwind after"));
            ui.label(powerwhittle_i18n::t!("turns"));
        }
    });
}

/// Which way `degrees` (counterclockwise from +X) points, in words.
fn facing(degrees: f64) -> String {
    let d = degrees.rem_euclid(360.0);
    let named = [
        (0.0, "right (+X)"),
        (90.0, "back (+Y)"),
        (180.0, "left (−X)"),
        (270.0, "front (−Y)"),
        (360.0, "right (+X)"),
    ];
    named
        .iter()
        .find(|(at, _)| (d - at).abs() < 0.5)
        .map_or_else(|| format!("{d:.0}°"), |(_, name)| (*name).to_owned())
}

/// The picture: the knife seen from above, its blade pointing along `blade_zero`, with an
/// arrow on each side to click (+X, +Y, −X, −Y) and a curved arrow for the way C turns.
#[expect(clippy::cast_possible_truncation, reason = "screen points")]
fn picture(ui: &mut egui::Ui, blade_zero: &mut f64, reverse: bool) {
    let size = 132.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let centre = rect.center();
    let ink = ui.visuals().text_color();
    let faint = ui.visuals().weak_text_color();
    let accent = ui.visuals().selection.bg_fill;
    let ring = size * 0.2;
    painter.circle_stroke(centre, ring, egui::Stroke::new(1.0, faint));
    // the blade: a narrow triangle from the center, its point along the facing
    let angle = blade_zero.to_radians() as f32;
    let along = egui::vec2(angle.cos(), -angle.sin());
    let across = egui::vec2(-along.y, along.x);
    let tip = centre + along * ring * 1.15;
    let heel = centre - along * ring * 0.6;
    painter.add(egui::Shape::convex_polygon(
        vec![
            tip,
            heel + across * ring * 0.18,
            heel - across * ring * 0.18,
        ],
        accent,
        egui::Stroke::new(1.0, ink),
    ));
    // which way C turns, as a small curved arrow round the ring
    let sweep: Vec<egui::Pos2> = (0..=12u8)
        .map(|i| {
            let a = (40.0 + 7.0 * f32::from(i)).to_radians();
            let a = if reverse { -a } else { a } + angle;
            centre + egui::vec2(a.cos(), -a.sin()) * ring * 1.45
        })
        .collect();
    if let [.., before, last] = sweep.as_slice() {
        painter.arrow(
            *before,
            (*last - *before) * 2.0,
            egui::Stroke::new(1.0, faint),
        );
    }
    painter.add(egui::Shape::line(sweep, egui::Stroke::new(1.0, faint)));
    // the four arrows to click
    for (degrees, label) in [(0.0, "+X"), (90.0, "+Y"), (180.0, "−X"), (270.0, "−Y")] {
        let a = f64::to_radians(degrees) as f32;
        let dir = egui::vec2(a.cos(), -a.sin());
        let at = centre + dir * size * 0.4;
        let hit = egui::Rect::from_center_size(at, egui::vec2(28.0, 28.0));
        let response = ui
            .interact(
                hit,
                ui.scope_id().with(("blade_arrow", label)),
                egui::Sense::click(),
            )
            .on_hover_hint(powerwhittle_i18n::t!("The blade faces this way at C0"));
        let on = (blade_zero.rem_euclid(360.0) - degrees).abs() < 0.5;
        let colour = if on || response.hovered() {
            accent
        } else {
            ink
        };
        let width = if on { 2.5 } else { 1.5 };
        painter.arrow(at - dir * 9.0, dir * 18.0, egui::Stroke::new(width, colour));
        painter.text(
            at - dir * 9.0 + side_of(dir) * 10.0,
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.0),
            faint,
        );
        if response.clicked() {
            *blade_zero = degrees;
        }
    }
}

/// A quarter turn from `dir`, for a label beside its arrow.
fn side_of(dir: egui::Vec2) -> egui::Vec2 {
    egui::vec2(dir.y, -dir.x)
}
