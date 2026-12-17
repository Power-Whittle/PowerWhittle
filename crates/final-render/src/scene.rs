//! What the card is told: where the camera is, the grid's size, the light and the material,
//! packed as `Scene` in `trace.wgsl` reads it; and the camera's rays, on the processor, for
//! the tests.

use crate::grid::{MOST_LEVELS, Pyramid};
use crate::look::{Kind, Light, Shine, Stock};

/// The wood grain's maths, as the 3D view draws it (`surface.wgsl`): how far its lines drift
/// and bunch, in line spacings over spacings, how sharp they are and how far they shift for
/// each mm down. The app's tests keep these the same as the 3D view's.
pub const GRAIN_DRIFTS: [(f64, f64); 2] = [(1.6, 53.0), (0.45, 17.3)];
pub const GRAIN_BUNCHES: [(f64, f64); 2] = [(0.6, 7.0), (0.3, 3.1)];
pub const GRAIN_SHARPNESS: i32 = 6;
pub const GRAIN_DEPTH_SHIFT: f64 = 3.0;

/// The bytes of `Scene` in `trace.wgsl`.
/// The bits of a seed the card gets: a float holds whole numbers this big exactly.
pub const SEED_BITS: u32 = 0x00FF_FFFF;
pub const SCENE_BYTES: usize = (17 + MOST_LEVELS) * 16;
/// Threads in a `trace` workgroup each way, and in a `measure` workgroup.
pub const TRACE_GROUP: u32 = 8;
pub const MEASURE_GROUP: u32 = 256;

/// How the camera sees the job, in the material's own millimetres (its lower left corner at
/// 0): the 3D view's camera, for any size of picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The point the camera is fitted round, and the bounding sphere's radius.
    pub middle: [f64; 3],
    pub radius: f64,
    /// The picture's right and up, and the way the camera looks; unit length.
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub forward: [f64; 3],
    /// How far, on the plane through `middle`, the picture's shorter side reaches either way
    /// from its centre, mm.
    pub half: f64,
    /// How far the picture is slid, mm on that plane (right, up).
    pub pan: [f64; 2],
    /// In perspective, the eye's distance from `middle`.
    pub eye: Option<f64>,
}

fn add(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

fn normalized(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
        .sqrt()
        .max(f64::MIN_POSITIVE);
    v.map(|c| c / l)
}

impl View {
    /// The ray through the point (`x`, `y`) pixels from the top left of a `width` x `height`
    /// picture: where it starts (outside the bounding sphere, or at the eye) and its way,
    /// mm. The twin of `camera_ray` in `trace.wgsl`.
    pub fn ray(&self, width: u32, height: u32, x: f64, y: f64) -> ([f64; 3], [f64; 3]) {
        let shorter = f64::from(width.min(height)) / 2.0;
        let u = (x - f64::from(width) / 2.0) / shorter * self.half - self.pan[0];
        let v = (f64::from(height) / 2.0 - y) / shorter * self.half - self.pan[1];
        let on_plane = add(add(self.middle, self.right, u), self.up, v);
        match self.eye {
            Some(e) => {
                let eye = add(self.middle, self.forward, -e);
                let way = normalized([
                    on_plane[0] - eye[0],
                    on_plane[1] - eye[1],
                    on_plane[2] - eye[2],
                ]);
                (eye, way)
            }
            None => (
                add(on_plane, self.forward, -2.0 * self.radius),
                self.forward,
            ),
        }
    }
}

/// Everything about a picture but its size and the samples: what the card draws.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub view: View,
    pub light: Light,
    pub stock: Stock,
    pub shine: Shine,
    /// The grid's cell, mm, and whether its cells are painted.
    pub cell: f64,
    pub painted: bool,
}

/// The part of a picture one round of work covers, pixels, and the samples it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub width: u32,
    pub height: u32,
    pub left: u32,
    pub top: u32,
    pub tile_width: u32,
    pub tile_height: u32,
    /// The samples each pixel has taken before this batch (0: the tile starts afresh).
    pub first: u32,
    pub samples: u32,
    /// The picture's seed: each turntable frame its own, so the same frame always comes out
    /// the same (0 for a still). Only its low 24 bits count.
    pub seed: u32,
}

/// An sRGB byte, linear.
fn linear(byte: u8) -> f32 {
    crate::picture::linear(byte)
}

impl Scene {
    /// `Scene` as `trace.wgsl` reads it, for `batch` over `pyramid`.
    #[expect(clippy::cast_possible_truncation, reason = "the card takes f32")]
    pub fn uniform(&self, pyramid: &Pyramid, batch: Batch) -> Vec<u8> {
        let mut out = Vec::with_capacity(SCENE_BYTES);
        let floats = |out: &mut Vec<u8>, v: [f64; 4]| {
            for x in v {
                out.extend_from_slice(&(x as f32).to_ne_bytes());
            }
        };
        let words = |out: &mut Vec<u8>, v: [u32; 4]| {
            for x in v {
                out.extend_from_slice(&x.to_ne_bytes());
            }
        };
        let base = pyramid.levels[0];
        let levels = u32::try_from(pyramid.levels.len()).expect("few levels");
        words(
            &mut out,
            [base.columns, base.rows, levels, u32::from(self.painted)],
        );
        floats(
            &mut out,
            [
                f64::from(pyramid.lowest),
                f64::from(pyramid.highest),
                self.cell,
                // the seed as a float: exact under 2^24
                f64::from(batch.seed & SEED_BITS),
            ],
        );
        let v = &self.view;
        let [mx, my, mz] = v.middle;
        floats(&mut out, [mx, my, mz, v.eye.unwrap_or(0.0)]);
        let [x, y, z] = v.right;
        floats(&mut out, [x, y, z, v.half]);
        let [x, y, z] = v.up;
        floats(&mut out, [x, y, z, v.pan[0]]);
        let [x, y, z] = v.forward;
        floats(&mut out, [x, y, z, v.pan[1]]);
        words(&mut out, [batch.width, batch.height, batch.left, batch.top]);
        words(
            &mut out,
            [
                batch.tile_width,
                batch.tile_height,
                batch.first,
                batch.samples,
            ],
        );
        let [x, y, z] = self.light.towards();
        floats(&mut out, [x, y, z, self.light.size.to_radians().cos()]);
        let rgb = |c: [f32; 3], w: f64| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2]), w];
        floats(&mut out, rgb(self.light.sun, v.radius));
        floats(&mut out, rgb(self.light.zenith, 0.0));
        floats(&mut out, rgb(self.light.horizon, 0.0));
        let [r, g, b] = self.stock.colour().map(linear);
        let kind = match self.stock.kind() {
            Kind::Wood => 0.0,
            Kind::Plain => 1.0,
            Kind::Plastic => 2.0,
            Kind::Metal => 3.0,
        };
        floats(&mut out, rgb([r, g, b], kind));
        let s = self.shine;
        floats(
            &mut out,
            [s.specular, s.gloss, s.deepen, s.scale].map(f64::from),
        );
        for [first, second] in [GRAIN_DRIFTS, GRAIN_BUNCHES] {
            floats(&mut out, [first.0, first.1, second.0, second.1]);
        }
        let grain = self.stock.grain();
        floats(
            &mut out,
            [
                f64::from(GRAIN_SHARPNESS),
                GRAIN_DEPTH_SHIFT,
                grain.map_or(1.0, |g| g.0),
                grain.map_or(0.0, |g| f64::from(g.1)),
            ],
        );
        for k in 0..MOST_LEVELS {
            let l = pyramid
                .levels
                .get(k)
                .copied()
                .unwrap_or(crate::grid::Level {
                    columns: 0,
                    rows: 0,
                    offset: 0,
                });
            words(&mut out, [l.columns, l.rows, l.offset, 0]);
        }
        debug_assert_eq!(out.len(), SCENE_BYTES);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;
    use crate::look::{Finish, Lighting, shine};

    pub(crate) fn from_above(perspective: bool) -> View {
        View {
            middle: [4.0, 4.0, 0.0],
            radius: 10.0,
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            forward: [0.0, 0.0, -1.0],
            half: 5.0,
            pan: [0.0, 0.0],
            eye: perspective.then_some(30.0),
        }
    }

    #[test]
    fn the_middle_pixel_looks_at_the_middle_and_the_edges_reach_half_either_way() {
        for perspective in [false, true] {
            let view = from_above(perspective);
            let (o, d) = view.ray(200, 100, 100.0, 50.0);
            assert_eq!(d, [0.0, 0.0, -1.0]);
            assert_eq!((o[0], o[1]), (4.0, 4.0));
            // the shorter side (100 tall) reaches 5 mm up from the middle at its top
            let (o, d) = view.ray(200, 100, 100.0, 0.0);
            let t = -o[2] / d[2];
            assert!((o[1] + d[1] * t - 9.0).abs() < 1e-9, "{o:?} {d:?}");
        }
    }

    #[test]
    fn a_slid_view_moves_the_picture_not_the_eye() {
        let mut view = from_above(true);
        view.pan = [2.0, 0.0];
        let (eye, d) = view.ray(100, 100, 50.0, 50.0);
        assert_eq!(eye, [4.0, 4.0, 30.0]);
        // the middle of the picture now looks 2 mm left of the middle
        let t = -eye[2] / d[2];
        assert!((eye[0] + d[0] * t - 2.0).abs() < 1e-9);
    }

    #[test]
    fn the_scene_packs_to_the_shader_s_size_with_the_grid_s_levels_last() {
        let g = Grid {
            columns: 5,
            rows: 3,
            cell: 0.5,
            bottom: -6.0,
            top: vec![0.0; 15],
            under: vec![],
            paint: vec![],
        };
        let p = g.pyramid();
        let scene = Scene {
            view: from_above(false),
            light: Lighting::Workshop.light(),
            stock: Stock::Oak,
            shine: shine(Stock::Oak, Finish::Oil),
            cell: 0.5,
            painted: false,
        };
        let batch = Batch {
            width: 64,
            height: 32,
            left: 16,
            top: 8,
            tile_width: 16,
            tile_height: 8,
            first: 4,
            samples: 2,
            seed: 0x0123_4567,
        };
        let bytes = scene.uniform(&p, batch);
        assert_eq!(bytes.len(), SCENE_BYTES);
        let word = |i: usize| u32::from_ne_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        let float = |i: usize| f32::from_ne_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!([word(0), word(1), word(2)], [5, 3, 4]);
        // heights in cells: the bottom 12 cells down
        assert_eq!([float(4), float(5), float(6)], [-12.0, 0.0, 0.5]);
        // the seed's low 24 bits, as a whole number
        assert_eq!(float(7), 2_311_527.0);
        // the batch, and the light's cone
        assert_eq!([word(24), word(25), word(26), word(27)], [64, 32, 16, 8]);
        assert_eq!([word(28), word(29), word(30), word(31)], [16, 8, 4, 2]);
        assert!(float(35) > 0.99 && float(35) < 1.0);
        // the grain's spacing and depth, then the levels
        assert_eq!([float(66), float(67)], [4.0, 0.3]);
        assert_eq!([word(68), word(69), word(70)], [5, 3, 0]);
        assert_eq!([word(72), word(73), word(74)], [3, 2, 15]);
        assert_eq!([word(76), word(77), word(78)], [2, 1, 21]);
    }
}
