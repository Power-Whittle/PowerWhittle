//! A sheet's photo and its areas: places on one particular sheet to work around, such as a knot
//! or split (scrap) or a figure to save (keep). The areas go to the Cut List Optimizer; the
//! photo stays with the cut list, to draw them on.

// the geometry reads best in its own letters: x, y on the sheet, u, v in an area or photo
#![allow(clippy::many_single_char_names)]

use serde::{Deserialize, Serialize};

/// A place on a sheet to work around: a rectangle or an ellipse, turned by `angle`. Sheet
/// millimeters from its corner, X along its length (as the add-on reads them).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Area {
    pub kind: AreaKind,
    pub shape: AreaShape,
    /// Its center.
    pub x: f64,
    pub y: f64,
    /// Its size before it is turned: along X, along Y.
    pub length: f64,
    pub width: f64,
    /// Turned counterclockwise, degrees.
    pub angle: f64,
    /// What it is ("knot"), for the person; the add-on ignores it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// What may happen to an area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaKind {
    /// Waste (a knot, a split): no piece holds it, but saw cuts may run through it.
    #[default]
    Scrap,
    /// Comes off whole: no piece holds it and no cut crosses it.
    Keep,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaShape {
    #[default]
    Rectangle,
    Ellipse,
}

impl Area {
    /// `(x, y)` in the area's own frame: from its center, along its turned length and width.
    pub fn local(&self, x: f64, y: f64) -> (f64, f64) {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (dx, dy) = (x - self.x, y - self.y);
        (dx * cos + dy * sin, -dx * sin + dy * cos)
    }

    /// Whether `(x, y)` on the sheet is inside the area.
    pub fn contains(&self, x: f64, y: f64) -> bool {
        let (u, v) = self.local(x, y);
        let (a, b) = (self.length / 2.0, self.width / 2.0);
        if a <= 0.0 || b <= 0.0 {
            return false;
        }
        match self.shape {
            AreaShape::Rectangle => u.abs() <= a && v.abs() <= b,
            AreaShape::Ellipse => (u / a).powi(2) + (v / b).powi(2) <= 1.0,
        }
    }

    /// Its outline on the sheet: the four corners, or `steps` points round the ellipse.
    #[allow(clippy::cast_precision_loss)]
    pub fn outline(&self, steps: usize) -> Vec<(f64, f64)> {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (a, b) = (self.length / 2.0, self.width / 2.0);
        let at = |u: f64, v: f64| (self.x + u * cos - v * sin, self.y + u * sin + v * cos);
        match self.shape {
            AreaShape::Rectangle => vec![at(-a, -b), at(a, -b), at(a, b), at(-a, b)],
            AreaShape::Ellipse => (0..steps.max(8))
                .map(|i| {
                    let t = std::f64::consts::TAU * i as f64 / steps.max(8) as f64;
                    at(a * t.cos(), b * t.sin())
                })
                .collect(),
        }
    }

    /// Hatching across the area, `spacing` apart, slanted at 45° to its length: each line as
    /// its two ends on the sheet.
    pub fn hatch(&self, spacing: f64) -> Vec<[(f64, f64); 2]> {
        let (a, b) = (self.length / 2.0, self.width / 2.0);
        if a <= 0.0 || b <= 0.0 || spacing <= 0.0 {
            return Vec::new();
        }
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let at = |u: f64, v: f64| (self.x + u * cos - v * sin, self.y + u * sin + v * cos);
        // lines u - v = c, run along (1, 1): from (c, 0) + t (1, 1)
        let reach = a + b;
        let mut out = Vec::new();
        let mut c = -reach + (reach % spacing) / 2.0;
        while c <= reach {
            if let Some((t0, t1)) = self.span(c, a, b) {
                out.push([at(c + t0, t0), at(c + t1, t1)]);
            }
            c += spacing;
        }
        out
    }

    /// Where the line `(c + t, t)` in the area's own frame is inside it: `t` from, to.
    fn span(&self, c: f64, a: f64, b: f64) -> Option<(f64, f64)> {
        let (t0, t1) = match self.shape {
            AreaShape::Rectangle => ((-a - c).max(-b), (a - c).min(b)),
            AreaShape::Ellipse => {
                // ((c + t) / a)^2 + (t / b)^2 = 1
                let (p, q) = (1.0 / (a * a), 1.0 / (b * b));
                let (qa, qb, qc) = (p + q, 2.0 * c * p, c * c * p - 1.0);
                let d = qb * qb - 4.0 * qa * qc;
                if d < 0.0 {
                    return None;
                }
                let r = d.sqrt();
                ((-qb - r) / (2.0 * qa), (-qb + r) / (2.0 * qa))
            }
        };
        (t1 > t0).then_some((t0, t1))
    }
}

/// A photo of one sheet, fitted to it: kept with the cut list only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SheetPhoto {
    /// The picture, as JPEG, in base64.
    pub jpeg: String,
    /// Its size, pixels.
    pub pixels: [u32; 2],
    /// Where each corner of the sheet is on the photo, as a share of its width and height from
    /// its top left: the sheet's corner at (0, 0), then (length, 0), (length, width), (0, width).
    pub corners: [[f64; 2]; 4],
    /// Moved, mm, after the corners are fitted.
    pub shift: [f64; 2],
    /// Grown (1 for none) and turned (degrees, counterclockwise) about the sheet's middle.
    pub scale: f64,
    pub angle: f64,
    /// How solid it is drawn, 0 to 1.
    pub opacity: f64,
}

impl Default for SheetPhoto {
    fn default() -> Self {
        Self {
            jpeg: String::new(),
            pixels: [0, 0],
            corners: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            shift: [0.0, 0.0],
            scale: 1.0,
            angle: 0.0,
            opacity: 0.7,
        }
    }
}

impl SheetPhoto {
    /// The map from a point on a `length` × `width` sheet to where it is on the photo (shares
    /// of the photo's width and height, from its top left), by the corners alone.
    pub fn sheet_to_photo(&self, length: f64, width: f64) -> Homography {
        let sheet = [[0.0, 0.0], [length, 0.0], [length, width], [0.0, width]];
        Homography::between(sheet, self.corners)
    }

    /// Where a point the corners put at `(x, y)` is drawn once moved, grown and turned.
    pub fn adjusted(&self, length: f64, width: f64, x: f64, y: f64) -> (f64, f64) {
        let (cx, cy) = (length / 2.0, width / 2.0);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (dx, dy) = ((x - cx) * self.scale, (y - cy) * self.scale);
        (
            cx + dx * cos - dy * sin + self.shift[0],
            cy + dx * sin + dy * cos + self.shift[1],
        )
    }
}

/// A plane-to-plane map that keeps straight lines straight (a photo taken at a slant).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Homography([f64; 9]);

impl Homography {
    /// The map that takes each of `from` to the matching `to`.
    pub fn between(from: [[f64; 2]; 4], to: [[f64; 2]; 4]) -> Self {
        // eight equations in the eight unknowns h0..h7 (h8 = 1)
        let mut m = [[0.0f64; 9]; 8];
        for i in 0..4 {
            let ([x, y], [u, v]) = (from[i], to[i]);
            m[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
            m[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
        }
        // Gauss-Jordan with partial pivoting
        for col in 0..8 {
            let pivot = (col..8)
                .max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs()))
                .unwrap_or(col);
            m.swap(col, pivot);
            let p = m[col][col];
            if p.abs() < 1e-12 {
                return Self::identity();
            }
            for value in &mut m[col][col..] {
                *value /= p;
            }
            let lead = m[col];
            for (r, row) in m.iter_mut().enumerate() {
                if r != col {
                    let f = row[col];
                    for (value, by) in row[col..].iter_mut().zip(&lead[col..]) {
                        *value -= f * by;
                    }
                }
            }
        }
        let mut h = [1.0; 9];
        for (value, row) in h.iter_mut().zip(&m) {
            *value = row[8];
        }
        Self(h)
    }

    pub fn identity() -> Self {
        Self([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    }

    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let h = &self.0;
        let w = h[6] * x + h[7] * y + h[8];
        let w = if w.abs() < 1e-12 { 1e-12 } else { w };
        (
            (h[0] * x + h[1] * y + h[2]) / w,
            (h[3] * x + h[4] * y + h[5]) / w,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_rectangle_holds_what_is_inside_it_only() {
        let a = Area {
            x: 100.0,
            y: 50.0,
            length: 40.0,
            width: 10.0,
            angle: 90.0,
            ..Area::default()
        };
        assert!(a.contains(100.0, 68.0) && !a.contains(118.0, 50.0));
        let e = Area {
            shape: AreaShape::Ellipse,
            angle: 0.0,
            ..a.clone()
        };
        assert!(e.contains(119.0, 50.0) && !e.contains(119.0, 54.0));
        assert_eq!(a.outline(4).len(), 4);
    }

    #[test]
    fn hatching_stays_inside_the_area() {
        for shape in [AreaShape::Rectangle, AreaShape::Ellipse] {
            let a = Area {
                shape,
                x: 300.0,
                y: 200.0,
                length: 120.0,
                width: 60.0,
                angle: 30.0,
                ..Area::default()
            };
            let lines = a.hatch(10.0);
            assert!(lines.len() > 5, "{shape:?}");
            for [(x0, y0), (x1, y1)] in lines {
                // the ends sit on the edge: a hair inward is inside
                let (mx, my) = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
                let pull = |x: f64, y: f64| (x + (mx - x) * 1e-6, y + (my - y) * 1e-6);
                let (ax, ay) = pull(x0, y0);
                let (bx, by) = pull(x1, y1);
                assert!(a.contains(ax, ay) && a.contains(bx, by), "{shape:?}");
            }
        }
    }

    #[test]
    fn the_corners_map_onto_the_photo_and_straight_lines_stay_straight() {
        let photo = SheetPhoto {
            corners: [[0.1, 0.9], [0.95, 0.8], [0.9, 0.15], [0.05, 0.1]],
            ..SheetPhoto::default()
        };
        let h = photo.sheet_to_photo(2440.0, 1220.0);
        let close =
            |(a, b): (f64, f64), [c, d]: [f64; 2]| (a - c).abs() < 1e-9 && (b - d).abs() < 1e-9;
        assert!(close(h.apply(0.0, 0.0), photo.corners[0]));
        assert!(close(h.apply(2440.0, 1220.0), photo.corners[2]));
        // the middle of an edge lies on the straight line between its corners
        let (mx, my) = h.apply(1220.0, 0.0);
        let [a, b] = [photo.corners[0], photo.corners[1]];
        let cross = (b[0] - a[0]) * (my - a[1]) - (b[1] - a[1]) * (mx - a[0]);
        assert!(cross.abs() < 1e-9);
    }

    #[test]
    fn a_new_photo_fills_the_sheet_upright() {
        let photo = SheetPhoto::default();
        let h = photo.sheet_to_photo(100.0, 50.0);
        let (u, v) = h.apply(0.0, 0.0);
        assert!(
            u.abs() < 1e-9 && (v - 1.0).abs() < 1e-9,
            "bottom left is the photo's bottom left"
        );
        assert_eq!(photo.adjusted(100.0, 50.0, 10.0, 10.0), (10.0, 10.0));
    }
}
