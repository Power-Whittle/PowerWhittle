//! A cut depth set past the material's bottom: every toolpath's depth fields turn red with a
//! line saying how far into the spoilboard the bit goes, and amber at exactly the thickness
//! (a clean cut right through, where the part comes loose without tabs).

use eframe::egui;
use powerwhittle_core::document::Units;
use powerwhittle_i18n::tr;
use serde_json::Value;

/// The toolpath settings that say how far below the material's surface a cut goes, each with
/// a Start Depth added when the form has one.
pub const DEPTHS: [&str; 11] = [
    "depth",
    "cut_depth",
    "flute_depth",
    "slot_depth",
    "max_carving_depth",
    "prism_depth",
    "max_cut_depth",
    "max_depth",
    "flat_depth",
    "pocket_depth",
    "start_depth",
];

/// How far past the bottom a cut must go to be past it, mm: a cut to exactly the thickness
/// is a clean cut right through.
pub const PAST: f64 = 1e-3;

/// Where a depth field's cut ends against the material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reach {
    /// Inside the material.
    Within,
    /// Exactly to its bottom: right through.
    Through,
    /// This far below its bottom, mm.
    Past(f64),
}

/// How deep the cut field `key` of `params` sets goes below the surface, mm: its value, with
/// a Start Depth before it; `None` when `key` is not a cut depth.
pub fn depth_of(key: &str, params: &Value) -> Option<f64> {
    if !DEPTHS.contains(&key) {
        return None;
    }
    let value = params.get(key)?.as_f64()?;
    let start = if key == "start_depth" {
        0.0
    } else {
        params
            .get("start_depth")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    };
    Some(value + start)
}

/// Where the cut field `key` of `params` ends in material `thickness` mm thick (0: not known).
/// A toolpath dropped onto the 3D model is measured from the model, so is not judged here.
pub fn reach(key: &str, params: &Value, thickness: f64) -> Reach {
    let Some(depth) = depth_of(key, params) else {
        return Reach::Within;
    };
    if thickness <= 0.0 || params["project_onto_model"] == true {
        return Reach::Within;
    }
    if depth > thickness + PAST {
        Reach::Past(depth - thickness)
    } else if depth >= thickness - PAST {
        Reach::Through
    } else {
        Reach::Within
    }
}

/// The deepest any of `params`' cut depths goes past material `thickness`, with its field:
/// what Calculate warns of.
pub fn deepest_past(params: &Value, thickness: f64) -> Option<(&'static str, f64)> {
    DEPTHS
        .iter()
        .filter_map(|&key| match reach(key, params, thickness) {
            Reach::Past(_) => Some((key, depth_of(key, params)?)),
            _ => None,
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The line under a depth field that reaches the material's bottom or past it, in the job's
/// `units`, and whether it is an error (past) rather than a heads-up (right through).
pub fn line(reach: Reach, depth: f64, thickness: f64, units: Units) -> Option<(String, bool)> {
    let (per, unit) = super::shown_in("mm", units).unwrap_or((1.0, "mm"));
    let shown = |mm: f64| {
        let text = format!("{:.3}", mm / per);
        format!(
            "{} {unit}",
            text.trim_end_matches('0').trim_end_matches('.')
        )
    };
    match reach {
        Reach::Within => None,
        Reach::Through => Some((
            tr!("depth-field-right-through", thickness = shown(thickness)),
            false,
        )),
        Reach::Past(past) => Some((
            tr!(
                "depth-field-past-material",
                depth = shown(depth),
                past = shown(past),
                thickness = shown(thickness)
            ),
            true,
        )),
    }
}

/// The line under form field `key` of a toolpath's `params`, as [`line`] says it, judged
/// against the material `look` shows; `None` on other forms.
pub fn judged(key: &str, params: &Value, look: &super::Look) -> Option<(String, bool)> {
    if !look.cuts {
        return None;
    }
    let thickness = look.material.thickness * super::unit_mm(look.units);
    let depth = depth_of(key, params)?;
    line(reach(key, params, thickness), depth, thickness, look.units)
}

/// A red frame round a depth field set past the material.
pub fn mark(ui: &egui::Ui, field: egui::Rect) {
    ui.painter().rect_stroke(
        field.expand(1.0),
        2.0,
        egui::Stroke::new(1.5, ui.visuals().error_fg_color),
        egui::StrokeKind::Outside,
    );
}

/// [`judged`]'s line as a row of its own under the field in the form's grid: red when the
/// cut goes `past` the bottom, amber when it cuts right through.
pub fn say(ui: &mut egui::Ui, words: &str, past: bool) {
    let colour = if past {
        ui.visuals().error_fg_color
    } else {
        ui.visuals().warn_fg_color
    };
    ui.label("");
    ui.add(egui::Label::new(egui::RichText::new(words).color(colour)).wrap());
    ui.end_row();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_depth_past_the_material_is_past_by_how_far_and_exactly_through_is_through() {
        let p = |depth: f64| serde_json::json!({ "depth": depth });
        assert_eq!(reach("depth", &p(6.0), 24.5), Reach::Within);
        assert_eq!(reach("depth", &p(24.5), 24.5), Reach::Through);
        assert!(matches!(reach("depth", &p(26.0), 24.5), Reach::Past(d) if (d - 1.5).abs() < 1e-9));
        // not known, or not a cut depth: nothing said
        assert_eq!(reach("depth", &p(26.0), 0.0), Reach::Within);
        assert_eq!(
            reach("passes", &serde_json::json!({ "passes": 99.0 }), 24.5),
            Reach::Within
        );
        // projected: measured from the model, judged after Calculate instead
        let projected = serde_json::json!({ "depth": 30.0, "project_onto_model": true });
        assert_eq!(reach("depth", &projected, 24.5), Reach::Within);
    }

    #[test]
    fn a_start_depth_counts_toward_the_cut_below_it() {
        let p = serde_json::json!({ "start_depth": 20.0, "flute_depth": 6.0 });
        assert!(matches!(reach("flute_depth", &p, 24.5), Reach::Past(d) if (d - 1.5).abs() < 1e-9));
        assert_eq!(reach("start_depth", &p, 24.5), Reach::Within);
        assert_eq!(deepest_past(&p, 24.5), Some(("flute_depth", 26.0)));
        assert_eq!(deepest_past(&p, 30.0), None);
    }
}
