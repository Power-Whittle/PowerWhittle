//! A toolpath set to cut deeper than the material is thick: Calculate stops to say the bit
//! will go into the machine bed, OK makes it as set and Cancel goes back with the cut depth
//! put at the material's thickness. Every toolpath's depth settings are judged so
//! ([`crate::form::past_material`]), as the form's red fields show while typing.

use super::CutCraftApp;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_core::document::Units;
use powerwhittle_i18n::tr;
use serde_json::Value;

/// A Calculate held back for the warning: the form, its settings, the depth they cut to and
/// the setting that does it.
#[derive(Clone, Debug)]
pub(super) struct DeepCut {
    pub id: &'static str,
    pub params: Value,
    pub depth: f64,
    pub key: &'static str,
}

/// How deep toolpath form `id`'s `params` cut, and with which setting, when that is past the
/// bottom of material `thickness` thick. A toolpath dropped onto the 3D model is measured
/// from the model, so is judged after it is made instead.
pub(super) fn too_deep(id: &str, params: &Value, thickness: f64) -> Option<(&'static str, f64)> {
    if !id.ends_with("_toolpath") {
        return None;
    }
    if params["through"] == true {
        return None;
    }
    crate::form::past_material::deepest_past(params, thickness)
}

/// The warning's words: how deep, and how thick the material is.
pub(super) fn warning(depth: f64, thickness: f64, units: Units) -> String {
    let (per, unit) = crate::form::shown_in("mm", units).unwrap_or((1.0, "mm"));
    let shown = |mm: f64| format!("{} {unit}", super::trimmed(mm / per));
    tr!(
        "depth-cuts-into-the-bed",
        depth = shown(depth),
        past = shown(depth - thickness),
        thickness = shown(thickness)
    )
}

impl CutCraftApp {
    /// The warning over everything while a Calculate waits on it.
    pub(super) fn deep_cut_warning(&mut self, ctx: &egui::Context) {
        let Some(held) = self.deep_cut.clone() else {
            return;
        };
        let thickness = self.doc.job.thickness;
        let (mut ok, mut cancel) = (false, false);
        egui::Modal::new(egui::Id::unique("deep_cut")).show(ctx, |ui| {
            ui.set_max_width(ui.spacing().interact_size.x * 6.0);
            ui.heading(tr!("depth-warning-deeper-than-the-material"));
            ui.label(warning(held.depth, thickness, self.doc.job.units));
            ui.label(tr!("depth-ok-makes-the-toolpath-as"));
            ui.separator();
            ui.horizontal(|ui| {
                ok = ui
                    .button(tr!("depth-ok"))
                    .on_hover_hint(tr!("depth-cut-this-deep-anyway-the"))
                    .clicked();
                cancel = ui
                    .button(tr!("depth-cancel"))
                    .on_hover_hint(tr!("depth-back-to-the-form-cutting"))
                    .clicked();
            });
        });
        if !(ok || cancel) {
            return;
        }
        self.deep_cut = None;
        if ok {
            self.calculate(held.id, &held.params);
        } else if let Some(form) = self.form.as_mut().filter(|f| f.id == held.id) {
            // the cut ends at the material's bottom, after any Start Depth
            let start = if held.key == "start_depth" {
                0.0
            } else {
                form.params["start_depth"].as_f64().unwrap_or(0.0)
            };
            form.params[held.key] = (thickness - start).max(0.0).into();
            form.dirty = true;
            self.status
                .set_message(&powerwhittle_i18n::tr!("status-cut-depth-is-thickness"));
        }
    }

    /// A form's Calculate (or Apply): held back for the warning when it cuts past the
    /// material, else made.
    pub(super) fn calculate_checked(&mut self, id: &'static str, params: &Value) {
        if let Some((key, depth)) = too_deep(id, params, self.doc.job.thickness) {
            self.deep_cut = Some(DeepCut {
                id,
                params: params.clone(),
                depth,
                key,
            });
            return;
        }
        self.calculate(id, params);
    }

    /// The form's settings made, what goes wrong put on the form.
    fn calculate(&mut self, id: &str, params: &Value) {
        // a job that goes on in the background puts what goes wrong on the form
        if let Some(open) = &mut self.form {
            open.error = None;
        }
        let result = self.apply_form(id, params);
        if let (Err(why), Some(open)) = (result, &mut self.form) {
            open.error = Some(why);
        }
    }
}
