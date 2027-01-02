//! Text kept text as its letters are moved, turned, mirrored or sized: its Draw Text settings
//! follow the letters, so Edit Text makes the text again where it now is.
//!
//! A move, or a sizing the same share both ways, goes into the settings themselves (the
//! anchor, the height, the box and the rest), so the form shows the sizes the text now has.
//! Anything else (a turn, a mirror, an uneven stretch) is kept as the text's placement
//! (`placed`), which Draw Text applies to the letters it lays out.

use super::{BTreeMap, ChangeBuilder, DAffine2, EntityId, Path, Point};
use crate::text_placement;
use serde_json::Value;

impl ChangeBuilder<'_> {
    /// The text settings of every text whose letters `moved` moves (each letter with its
    /// transform) follow them. A text only some of whose letters moved, or moved differently,
    /// can't be made again from settings: it becomes curves, and the change says so.
    /// Another tool's text (a dimension's) is left as it is.
    pub fn carry_texts(&mut self, moved: &BTreeMap<EntityId, DAffine2>) {
        if moved.is_empty() {
            return;
        }
        let mut curves = 0;
        for (&group, text) in &self.doc.texts.clone() {
            if text.get("command").is_some() {
                continue;
            }
            let ts: Vec<Option<&DAffine2>> = (self.doc.members_under(group).iter())
                .map(|id| moved.get(id).filter(|t| **t != DAffine2::IDENTITY))
                .collect();
            if ts.iter().all(Option::is_none) {
                continue;
            }
            let kept = match ts[0] {
                Some(t) if ts.iter().all(|other| *other == Some(t)) => placed_text(text, t),
                _ => None,
            };
            if kept.is_none() {
                curves += 1;
            }
            self.set_text(group, kept);
        }
        if curves > 0 {
            self.note(powerwhittle_i18n::tr!(
                "status-text-partly-to-curves",
                count = curves
            ));
        }
    }
}

/// Text settings `text` for its letters transformed by `t`. `None` for another tool's
/// settings moved anywhere (a dimension's, their tool under `command`): they point at what
/// was measured, which the letters are no longer at.
pub(super) fn placed_text(text: &Value, t: &DAffine2) -> Option<Value> {
    if *t == DAffine2::IDENTITY {
        return Some(text.clone());
    }
    if text.get("command").is_some() {
        return None;
    }
    let placed = text_placement::of(text);
    // a move or an even sizing is one still, seen from how the text is placed: it goes into
    // the settings, so the form keeps showing the sizes the letters have
    if let Some(sized) = sized_text(text, &(placed.inverse() * *t * placed)) {
        return Some(sized);
    }
    let mut text = text.clone();
    text_placement::set(&mut text, *t * placed);
    Some(text)
}

/// Text settings `text` for its letters sized by `t`, when `t` only moves them and sizes them
/// the same share both ways: every length in them (the letters' height and sizes, the box,
/// the shape, the kerning, the curve and its offset) sized with them, so the text made again
/// from them is where the letters are now. `None` for any other `t`.
fn sized_text(text: &Value, t: &DAffine2) -> Option<Value> {
    let m = t.matrix2;
    let s = m.x_axis.x;
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * s.abs();
    let even = near(m.x_axis.y, 0.0) && near(m.y_axis.x, 0.0) && near(m.y_axis.y, s);
    if !(s > 0.0 && even) {
        return None;
    }
    let mut text = text.clone();
    let times = |v: &mut Value| {
        if let Some(n) = v.as_f64() {
            *v = (n * s).into();
        }
    };
    if let (Some(x), Some(y)) = (text["anchor"]["x"].as_f64(), text["anchor"]["y"].as_f64()) {
        let at = t.transform_point2(Point::new(x, y));
        text["anchor"] = serde_json::json!({ "x": at.x, "y": at.y });
    }
    if let Some(height) = text.get_mut("height") {
        times(height);
    }
    if text.get("box_size").is_some_and(Value::is_object) {
        times(&mut text["box_size"]["x"]);
        times(&mut text["box_size"]["y"]);
    }
    if let Some(styles) = text.get_mut("styles").and_then(|s| s.as_array_mut()) {
        for style in styles {
            if let Some(size) = style.get_mut("size") {
                times(size);
            }
        }
    }
    if let Some(kerns) = (text.get_mut("spacing"))
        .and_then(|s| s.get_mut("kerning"))
        .and_then(|k| k.as_array_mut())
    {
        for kern in kerns {
            if let Some(extra) = kern.get_mut(2) {
                times(extra);
            }
        }
    }
    let path_sized = |v: &mut Value| {
        if let Ok(path) = serde_json::from_value::<Path>(v.clone()) {
            *v = serde_json::to_value(path.transformed(t)).expect("paths serialize");
        }
    };
    if let Some(shape) = text.get_mut("shape").filter(|s| !s.is_null()) {
        path_sized(shape);
    }
    if let Some(on_curve) = text.get_mut("on_curve").filter(|o| o.is_object()) {
        path_sized(&mut on_curve["curve"]);
        if let Some(offset) = on_curve.get_mut("params").and_then(|p| p.get_mut("offset")) {
            times(offset);
        }
    }
    Some(text)
}
