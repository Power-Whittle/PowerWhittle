//! The Drag Knife form and the machine's knife axis: Blade turned by is offered only on a
//! machine with Knife (C) as its Fourth axis, cutting a flat job (rotary toolpaths and the knife
//! axis never show together), and a new Drag Knife on such a machine turns its blade with it.

use super::{CutCraftApp, OpenForm};
use eframe::egui;
use serde_json::Value;

/// The Drag Knife toolpath's command id.
const DRAG_KNIFE: &str = "drag_knife_toolpath";

/// Its Blade turned by setting.
const TURNED_BY: &str = "blade_turned_by";

impl CutCraftApp {
    /// Whether the knife axis can turn a knife here: the active machine has Knife (C) its
    /// firmware drives, and the job is flat.
    pub(super) fn knife_axis_offered(&self) -> bool {
        self.doc.job.rotary.is_none()
            && self
                .machines
                .active()
                .is_some_and(powerwhittle_machines::Machine::has_knife_axis)
    }

    /// A new Drag Knife toolpath turns its blade with the knife axis where it is offered.
    pub(super) fn fill_knife_axis(&self, command: &str, params: &mut Value) {
        if command == DRAG_KNIFE && self.knife_axis_offered() {
            params[TURNED_BY] = Value::from("knife_axis");
        }
    }
}

/// Under Drag Knife's settings, with the knife axis: what the sharp corner choice leaves to
/// do, said where it is picked (an overcut needs the sheet held down).
pub(super) fn corner_note(ui: &mut egui::Ui, params: &Value) {
    if params.get(TURNED_BY).and_then(Value::as_str) != Some("knife_axis") {
        return;
    }
    match params.get("sharp_corners").and_then(Value::as_str) {
        Some("overcut") => {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                powerwhittle_i18n::t!(
                    "Overcut cuts pieces free at their corners, so they can move under the knife: \
                     hold the sheet down with a vacuum table or clamps"
                ),
            );
        }
        Some("undercut") | None => {
            ui.weak(powerwhittle_i18n::t!(
                "Sharp corners are left joined by the overshoot, so pieces stay put: cut \
                 them free with a craft knife once the job is done"
            ));
        }
        _ => {}
    }
}

/// Where the knife axis is not `offered`, Drag Knife's Blade turned by is taken off the form
/// and set back to Swivel; whether that changed its settings.
pub(super) fn offer_knife_axis(open: &mut OpenForm, offered: bool) -> bool {
    if open.id != DRAG_KNIFE || offered {
        return false;
    }
    open.fields.retain(|f| f.key != TURNED_BY);
    swivel_unless_offered(&mut open.params)
}

/// Sets `params`' Blade turned by back to Swivel; whether it was anything else.
fn swivel_unless_offered(params: &mut Value) -> bool {
    let swivel = Value::from("swivel");
    match params.get(TURNED_BY) {
        Some(now) if *now != swivel => {
            params[TURNED_BY] = swivel;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knife_axis_setting_goes_back_to_swivel_where_it_is_not_offered() {
        let mut params = serde_json::json!({ "blade_turned_by": "knife_axis" });
        assert!(swivel_unless_offered(&mut params));
        assert_eq!(params[TURNED_BY], "swivel");
        assert!(!swivel_unless_offered(&mut params), "already swivel");
    }
}
