//! What a bit can do against what a toolpath asks of it: the Bit Library's stepovers are the
//! most a toolpath can step sideways with the bit. A toolpath's form starts at them and can
//! lower them (a finer finish, a gentler cut), never raise them. The toolpath keeps what it
//! asks for on its own copy of the bit.

use super::{HoverHint, Tool, ToolDatabase, Value, egui, tr, trimmed};
use cut_craft_bug_report::number::Number;
use cut_craft_core::document::Units;

/// Which of a bit's two stepovers a toolpath steps by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// The clearing (roughing) stepover: pockets, flat bottoms, 3D roughing.
    Clearing,
    /// The finishing stepover: 3D finishing, V-carved edges, chamfers, mouldings.
    Finishing,
}

/// The stepovers toolpath form `form` cuts with, as its toolpath reads them; none for one
/// that does not step sideways (Profile, Drilling).
pub(super) fn steps(form: &str) -> &'static [Step] {
    match form {
        "pocket_toolpath"
        | "sketch_carving_toolpath"
        | "inlay_toolpath"
        | "3d_roughing_toolpath"
        | "rotary_roughing_toolpath"
        | "surfacing_toolpath" => &[Step::Clearing],
        "chamfer_toolpath"
        | "rounding_toolpath"
        | "moulding_toolpath"
        | "rotary_machining_toolpath"
        | "rotary_finishing_toolpath"
        | "rotary_details_toolpath"
        | "3d_pencil_toolpath"
        | "3d_finishing_toolpath" => &[Step::Finishing],
        "vcarve_engrave_toolpath" | "vcarve_inlay_toolpath" | "rotary_lathe_toolpath" => {
            &[Step::Clearing, Step::Finishing]
        }
        _ => &[],
    }
}

/// The most `listed` (the Bit Library's bit) can step over by, as a share of its diameter.
pub(super) fn most(step: Step, listed: &Tool) -> f64 {
    match step {
        Step::Clearing => listed.stepover,
        Step::Finishing => listed.finishing_stepover(),
    }
}

/// What `tool` (a toolpath's copy) steps over by.
fn asked(step: Step, tool: &Tool) -> f64 {
    match step {
        Step::Clearing => tool.stepover,
        Step::Finishing => tool.finishing_stepover(),
    }
}

/// Has `tool` step over by `share`, no more than `listed` can.
pub(super) fn set(step: Step, tool: &mut Tool, listed: &Tool, share: f64) {
    let share = share.min(most(step, listed)).max(0.0);
    match step {
        Step::Clearing => {
            // a finishing stepover that followed the clearing one keeps what it was
            if tool.finish_stepover <= 0.0 {
                tool.finish_stepover = tool.stepover;
            }
            tool.stepover = share;
        }
        Step::Finishing => tool.finish_stepover = share,
    }
}

/// Brings each of `steps` on `tool` down to `listed`'s, where the Bit Library has lowered it
/// since; whether any came down.
pub(super) fn held_to_most(tool: &mut Tool, listed: &Tool, steps: &[Step]) -> bool {
    let mut changed = false;
    for &step in steps {
        if asked(step, tool) > most(step, listed) + 1e-9 {
            set(step, tool, listed, most(step, listed));
            changed = true;
        }
    }
    changed
}

/// The Bit block's stepover rows on form `form`: each stepover its toolpath cuts with, up to
/// the Bit Library's for the bit. Whether one changed.
pub(super) fn stepover_rows(
    ui: &mut egui::Ui,
    form: &str,
    params: &mut Value,
    tools: &ToolDatabase,
    units: Units,
) -> bool {
    let steps = steps(form);
    if steps.is_empty() {
        return false;
    }
    let Ok(mut tool) = serde_json::from_value::<Tool>(params["tool"].clone()) else {
        return false;
    };
    // the Bit Library's, for its material; the toolpath's own for a bit not in it
    let listed = tools
        .get(&tool.name)
        .map_or_else(|| tool.clone(), |t| t.for_material(&tools.material));
    let mut changed = held_to_most(&mut tool, &listed, steps);
    for &step in steps {
        let (label, hint) = match (step, steps.len()) {
            (_, 1) => (tr!("bit-stepover"), tr!("bit-stepover.tooltip")),
            (Step::Clearing, _) => (
                tr!("bit-stepover-clearing"),
                tr!("bit-stepover-clearing.tooltip"),
            ),
            (Step::Finishing, _) => (
                tr!("bit-stepover-finishing"),
                tr!("bit-stepover-finishing.tooltip"),
            ),
        };
        let top = most(step, &listed) * 100.0;
        let mut percent = asked(step, &tool) * 100.0;
        ui.horizontal_wrapped(|ui| {
            ui.label(&label).on_hover_hint(&hint);
            let edit = ui.add(
                Number::new(&mut percent)
                    .range(0.0..=top)
                    .max_decimals(2)
                    .suffix(" %")
                    .name(&label),
            );
            crate::marks::note(ui, &format!("field:{label}"), edit.rect);
            if edit.changed() {
                set(step, &mut tool, &listed, percent / 100.0);
                changed = true;
            }
            // what the percentage is on this bit, as it changes, in a place as wide as the
            // most it can say, so typing never wraps the row differently
            let widest = tr!(
                "bit-stepover-distance",
                distance = distance(top, &tool, units)
            );
            let room = egui::WidgetText::from(widest.as_str())
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                )
                .size();
            ui.add_sized(
                room,
                egui::Label::new(tr!(
                    "bit-stepover-distance",
                    distance = distance(percent, &tool, units)
                ))
                .wrap_mode(egui::TextWrapMode::Extend),
            );
            ui.weak(tr!(
                "bit-stepover-most",
                most = trimmed(top),
                distance = distance(top, &listed, units)
            ));
        });
    }
    if changed {
        params["tool"] = serde_json::to_value(&tool).expect("a tool serialises");
    }
    changed
}

/// How far `percent` of `tool`'s width steps sideways, in `units` with its unit (`1.27 mm`,
/// `0.05 in`): stepovers are a share of the bit's diameter.
pub(super) fn distance(percent: f64, tool: &Tool, units: Units) -> String {
    super::tool_sections::shown_length(percent / 100.0 * tool.diameter, units)
}

#[cfg(test)]
mod tests;
