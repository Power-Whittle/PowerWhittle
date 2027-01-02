//! Where text was turned, mirrored or stretched to after it was drawn: kept with its Draw
//! Text settings as `placed`, the six numbers of a 2D transform (the two axes, then the
//! move), and applied to the letters laid out from the rest of the settings. Text without it
//! is where its settings put it. An older PowerWhittle ignores it: Edit Text there makes the
//! text again as it was first drawn.

use glam::{DAffine2, DMat2, DVec2};
use serde_json::Value;

/// The key the placement is kept under.
pub const KEY: &str = "placed";

/// The transform six numbers stand for: x axis, y axis, move.
#[must_use]
pub fn from_array(a: [f64; 6]) -> DAffine2 {
    DAffine2::from_mat2_translation(
        DMat2::from_cols(DVec2::new(a[0], a[1]), DVec2::new(a[2], a[3])),
        DVec2::new(a[4], a[5]),
    )
}

/// The six numbers `t` is kept as.
#[must_use]
pub fn to_array(t: &DAffine2) -> [f64; 6] {
    let (x, y, m) = (t.matrix2.x_axis, t.matrix2.y_axis, t.translation);
    [x.x, x.y, y.x, y.y, m.x, m.y]
}

/// The placement text settings `text` keep; none is no change.
#[must_use]
pub fn of(text: &Value) -> DAffine2 {
    serde_json::from_value::<[f64; 6]>(text[KEY].clone()).map_or(DAffine2::IDENTITY, from_array)
}

/// Keeps `t` as the placement of text settings `text`, taking the key away when it changes
/// nothing.
pub fn set(text: &mut Value, t: DAffine2) {
    let Some(map) = text.as_object_mut() else {
        return;
    };
    if t.abs_diff_eq(DAffine2::IDENTITY, 1e-12) {
        map.remove(KEY);
    } else {
        map.insert(KEY.into(), serde_json::json!(to_array(&t)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placement_is_kept_and_read_back_and_none_is_no_change() {
        let t = DAffine2::from_angle_translation(0.5, DVec2::new(3.0, -2.0))
            * DAffine2::from_scale(DVec2::new(-1.0, 2.0));
        let mut text = serde_json::json!({ "text": "HI" });
        assert_eq!(of(&text), DAffine2::IDENTITY);
        set(&mut text, t);
        assert!(of(&text).abs_diff_eq(t, 1e-12));
        set(&mut text, DAffine2::IDENTITY);
        assert!(text.get(KEY).is_none(), "{text}");
    }
}
