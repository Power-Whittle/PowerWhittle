//! A toolpath set to cut deeper than the material is thick: Calculate stops to say the bit
//! will go into the machine bed, OK makes it as set and Cancel goes back with the cut depth
//! put at the material's thickness.

use super::CutCraftApp;
use cut_craft_bug_report::hint::HoverHint;
use cut_craft_core::document::Units;
use cut_craft_i18n::tr;
use eframe::egui;
use serde_json::Value;

/// How far past the material's bottom a cut must go to be warned of, mm: a cut to exactly
/// the thickness (a clean cut right through) is not.
const PAST: f64 = 1e-3;

/// A Calculate held back for the warning: the form, its settings and how far they cut.
#[derive(Clone, Debug)]
pub(super) struct DeepCut {
    pub id: &'static str,
    pub params: Value,
    pub deep: TooDeep,
}

/// A cut past the material's bottom: how deep it goes, the setting that sets its bottom,
/// that setting's value for a cut right through, and every setting to mark red.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TooDeep {
    pub depth: f64,
    pub bottom: &'static str,
    pub through: f64,
    pub keys: Vec<&'static str>,
}

/// The setting of form `id` that sets how far below the start depth (or the surface, for
/// a form with none) its cut goes. Forms that cut the 3D model, or nothing below the
/// surface, have none.
fn bottom_of(id: &str, params: &Value) -> Option<&'static str> {
    Some(match id {
        "profile_toolpath" | "pocket_toolpath" | "drilling_toolpath" | "drill_bank_toolpath"
        | "quick_engrave_toolpath" | "surfacing_toolpath" => "depth",
        "vcarve_engrave_toolpath" if params["place"] == "fill" => "flat_depth",
        "vcarve_engrave_toolpath" => "depth",
        "fluting_toolpath" => "flute_depth",
        "sketch_carving_toolpath" | "inlay_toolpath" => "cut_depth",
        "thread_milling_toolpath" => "max_depth",
        "prism_toolpath" => "prism_depth",
        "photo_vcarve_toolpath" => "max_carving_depth",
        "keyhole_toolpath" => "slot_depth",
        "vcarve_inlay_toolpath" => "pocket_depth",
        "texture_toolpath" => "max_cut_depth",
        "chamfer_toolpath" => "start_depth",
        _ => return None,
    })
}

/// How far form `id`'s `params` cut past the bottom of material `thickness` thick, when
/// they do. A toolpath dropped onto the 3D model never goes below the material, and
/// Profile's old Cut right through tick cuts to the thickness exactly, so neither is.
pub(super) fn too_deep(id: &str, params: &Value, thickness: f64) -> Option<TooDeep> {
    if thickness <= 0.0 || params["project_onto_model"] == true || params["through"] == true {
        return None;
    }
    let bottom = bottom_of(id, params)?;
    let start = match bottom {
        "start_depth" => 0.0,
        _ => params["start_depth"].as_f64().unwrap_or(0.0),
    };
    let depth = start + params[bottom].as_f64()?;
    if depth <= thickness + PAST {
        return None;
    }
    let mut keys = vec![bottom];
    if start > 0.0 {
        keys.push("start_depth");
    }
    Some(TooDeep {
        depth,
        bottom,
        through: (thickness - start).max(0.0),
        keys,
    })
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
            ui.label(warning(held.deep.depth, thickness, self.doc.job.units));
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
            form.params[held.deep.bottom] = held.deep.through.into();
            form.params["through"] = false.into();
            form.dirty = true;
            self.status
                .set_message(&cut_craft_i18n::tr!("status-cut-depth-is-thickness"));
        }
    }

    /// A form's Calculate (or Apply): held back for the warning when it cuts past the
    /// material, else made.
    pub(super) fn calculate_checked(&mut self, id: &'static str, params: &Value) {
        if let Some(deep) = too_deep(id, params, self.doc.job.thickness) {
            self.deep_cut = Some(DeepCut {
                id,
                params: params.clone(),
                deep,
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
