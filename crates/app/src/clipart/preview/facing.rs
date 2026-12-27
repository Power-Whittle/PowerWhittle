//! Which way a model faces, for its preview. Not every file is saved lying down: some are
//! saved standing up, lying on their back, upside down or tilted. A model with a flat back
//! (most reliefs) is seen square on to that back, from the side its shape is on, whatever
//! way the back faces; anything else is seen from whichever of its six square-on sides
//! shows the most of it. Turn Preview turns the picture, or shows the other side, when
//! that still picks wrong.

use super::{Heights, VIEWS, from_triangles};
use powerwhittle_core::glam::DVec3;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// How much of a model's surface must face one way for that to be its flat back.
const FLAT_BACK: f64 = 0.3;

/// Turn Preview: how a preview is turned from the way it was first shown, kept for the
/// file. Quarter turns clockwise, and whether the other side of the model is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Turn {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub quarters: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub over: bool,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes it by reference"
)]
fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl Turn {
    /// Not turned at all.
    pub fn is_none(self) -> bool {
        self == Self::default()
    }

    /// As [`Turn::is_none`], for serde.
    #[allow(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde passes it by reference"
    )]
    pub fn is_none_ref(&self) -> bool {
        self.is_none()
    }

    /// A quarter turn more clockwise (`by` 1) or counterclockwise (`by` 3).
    #[must_use]
    pub fn turned(self, by: u8) -> Self {
        Self {
            quarters: (self.quarters + by) % 4,
            ..self
        }
    }

    /// The other side shown (or the first side again).
    #[must_use]
    pub fn turned_over(self) -> Self {
        Self {
            over: !self.over,
            ..self
        }
    }

    /// `image` turned this many quarter turns.
    pub fn apply(self, image: image::RgbaImage) -> image::RgbaImage {
        use image::imageops::{rotate90, rotate180, rotate270};
        match self.quarters % 4 {
            1 => rotate90(&image),
            2 => rotate180(&image),
            3 => rotate270(&image),
            _ => image,
        }
    }
}

/// `triangles` seen the way they face (from behind when `over`), `pixels` square; and how
/// big they are seen that way: across, up, and deep.
pub(super) fn seen(
    triangles: &[[DVec3; 3]],
    pixels: usize,
    over: bool,
) -> Option<(Heights, [f64; 3])> {
    let (view, heights) = match flat_back(triangles) {
        Some(back) => front_of(triangles, back, pixels)?,
        None => square_on(triangles, pixels)?,
    };
    let size = view.map(|along| {
        let (lo, hi) =
            (triangles.iter().flatten()).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                let d = p.dot(along);
                (lo.min(d), hi.max(d))
            });
        hi - lo
    });
    if !over {
        return Some((heights, size));
    }
    let [right, up, out] = view;
    from_triangles(triangles, [-right, up, -out], pixels).map(|(h, _)| (h, size))
}

/// The way a model's flat back faces (either way along it), if it has one: the facing
/// direction a large share of its surface has.
fn flat_back(triangles: &[[DVec3; 3]]) -> Option<DVec3> {
    let mut facing: HashMap<[i32; 3], DVec3> = HashMap::new();
    let mut total = 0.0;
    for [a, b, c] in triangles {
        let normal = (*b - *a).cross(*c - *a) / 2.0;
        let area = normal.length();
        if !area.is_finite() || area <= 0.0 {
            continue;
        }
        total += area;
        // directions within a few degrees of each other count as one
        #[expect(clippy::cast_possible_truncation, reason = "in -10..=10")]
        let key = (normal / area * 10.0).round().to_array().map(|v| v as i32);
        *facing.entry(key).or_default() += normal;
    }
    let (_, most) =
        (facing.into_iter()).max_by(|(_, a), (_, b)| a.length().total_cmp(&b.length()))?;
    (most.length() >= FLAT_BACK * total).then(|| most.normalize())
}

/// A model with a flat back facing along `back`, seen square on to it: from the side with
/// more relief, which is its front (a file's faces may be the wrong way out, so they
/// aren't trusted for this).
fn front_of(triangles: &[[DVec3; 3]], back: DVec3, pixels: usize) -> Option<([DVec3; 3], Heights)> {
    // upright in the picture: the model's Z, unless it is seen from (nearly) along Z
    let out = -back;
    let world_up = if out.z.abs() > 0.7 {
        DVec3::Y
    } else {
        DVec3::Z
    };
    let up = (world_up - out * world_up.dot(out)).normalize();
    let ahead = [up.cross(out), up, out];
    let behind = [-ahead[0], up, back];
    let (front, _) = from_triangles(triangles, ahead, pixels)?;
    let (rear, _) = from_triangles(triangles, behind, pixels)?;
    Some(if relief(&rear) > relief(&front) {
        (behind, rear)
    } else {
        (ahead, front)
    })
}

/// How much the heights seen vary: a flat back seen square on varies hardly at all.
#[expect(clippy::cast_precision_loss, reason = "pixel counts are small")]
fn relief(Heights(z, _): &Heights) -> f64 {
    let shown: Vec<f64> = z.iter().copied().filter(|h| !h.is_nan()).collect();
    let mean = shown.iter().sum::<f64>() / shown.len().max(1) as f64;
    shown.iter().map(|h| (h - mean).powi(2)).sum::<f64>() / shown.len().max(1) as f64
}

/// The square-on view of `triangles` that shows the most of them: the side with the
/// largest outline (a statue from the front), and of it and the side opposite, the front
/// (from above, or -Y) unless the other has far more relief.
#[expect(clippy::cast_precision_loss, reason = "pixel counts are small")]
fn square_on(triangles: &[[DVec3; 3]], pixels: usize) -> Option<([DVec3; 3], Heights)> {
    let outline = |(Heights(z, _), scale): &(Heights, f64)| {
        z.iter().filter(|h| !h.is_nan()).count() as f64 / (scale * scale)
    };
    // the first three views and their opposites (the last three) have the same outline
    let mut best: Option<(usize, (Heights, f64))> = None;
    for (i, view) in VIEWS[..3].iter().enumerate() {
        let seen = from_triangles(triangles, *view, pixels)?;
        // a little larger to win, so near ties go to the view listed first
        if best
            .as_ref()
            .is_none_or(|(_, b)| outline(&seen) > outline(b) * 1.05)
        {
            best = Some((i, seen));
        }
    }
    let (i, (front, _)) = best?;
    let (back, _) = from_triangles(triangles, VIEWS[i + 3], pixels)?;
    // well ahead to win: a figure carved all round keeps its front
    Some(if relief(&back) > relief(&front) * 2.0 {
        (VIEWS[i + 3], back)
    } else {
        (VIEWS[i], front)
    })
}

#[cfg(test)]
mod tests {
    use super::super::{SIZE, shade};
    use super::*;
    use image::RgbaImage;

    /// A relief: a 10 square plate with a pyramid 5 high on it, its back flat.
    fn relief_plate() -> Vec<[DVec3; 3]> {
        let peak = DVec3::new(5.0, 5.0, 5.0);
        let c = [
            DVec3::new(0.0, 0.0, 0.0),
            DVec3::new(10.0, 0.0, 0.0),
            DVec3::new(10.0, 10.0, 0.0),
            DVec3::new(0.0, 10.0, 0.0),
        ];
        (0..4)
            .map(|i| [c[i], c[(i + 1) % 4], peak])
            .chain([[c[0], c[2], c[1]], [c[0], c[3], c[2]]])
            .collect()
    }

    /// `triangles` turned `degrees` about X.
    fn tilted(triangles: &[[DVec3; 3]], degrees: f64) -> Vec<[DVec3; 3]> {
        let (s, c) = degrees.to_radians().sin_cos();
        (triangles.iter())
            .map(|t| t.map(|p| DVec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)))
            .collect()
    }

    fn brightness(image: &RgbaImage, x: u32, y: u32) -> u32 {
        image.get_pixel(x, y).0[..3]
            .iter()
            .map(|&c| u32::from(c))
            .sum()
    }

    /// Seen from its front: the pyramid's point in the middle, lit from the top left.
    fn from_the_front(image: &RgbaImage) {
        let (q, h) = (SIZE / 4, SIZE / 2);
        assert_eq!(image.get_pixel(h, h).0[3], 255);
        assert!(
            brightness(image, q, h) > brightness(image, SIZE - q, h),
            "left lit"
        );
        assert!(
            brightness(image, h, q) > brightness(image, h, SIZE - q),
            "top lit"
        );
    }

    /// A relief saved tilted is still seen square on, from the front; so is one whose faces
    /// are the wrong way out (as the speckled Bull, Fireman and Skull's were), and one on
    /// its back.
    #[test]
    fn tilted_reliefs_seen_from_the_front() {
        for degrees in [30.0, -50.0, 180.0] {
            let model = tilted(&relief_plate(), degrees);
            let image = shade(&seen(&model, SIZE as usize, false).unwrap().0).unwrap();
            from_the_front(&image);
            let inside_out: Vec<_> = (model.iter()).map(|[a, b, c]| [*a, *c, *b]).collect();
            let image = shade(&seen(&inside_out, SIZE as usize, false).unwrap().0).unwrap();
            from_the_front(&image);
        }
    }

    /// Turned over, the flat back shows: hardly any relief.
    #[test]
    fn turned_over_shows_the_back() {
        let model = tilted(&relief_plate(), 30.0);
        let (front, size) = seen(&model, SIZE as usize, false).unwrap();
        let (back, _) = seen(&model, SIZE as usize, true).unwrap();
        assert!(relief(&back) * 10.0 < relief(&front));
        // 10 across, 10 up, 5 deep, however it was tilted
        for (got, want) in size.iter().zip([10.0, 10.0, 5.0]) {
            assert!((got - want).abs() < 1e-9, "{size:?}");
        }
    }

    #[test]
    fn turns() {
        let turn = Turn::default().turned(3).turned(3).turned_over();
        assert_eq!(
            turn,
            Turn {
                quarters: 2,
                over: true
            }
        );
        assert!(turn.turned(2).turned_over().is_none());
        let mut image = RgbaImage::new(2, 1);
        image.put_pixel(1, 0, image::Rgba([9, 9, 9, 9]));
        // a quarter turn clockwise: the right end goes to the bottom
        assert_eq!(
            Turn::default().turned(1).apply(image).get_pixel(0, 1).0,
            [9; 4]
        );
    }
}
