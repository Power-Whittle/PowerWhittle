//! What Final Rendering takes from the 3D view: the material as a grid, and the view's
//! camera as the path tracer's, so the picture is framed as the view is.

use super::{Camera, Framing, Orbit};
use eframe::egui::Rect;
use powerwhittle_core::glam::DVec3;
use powerwhittle_core::simulation::Material;
use powerwhittle_final_render::grid::Grid;
use powerwhittle_final_render::scene::View;

/// `material` as the path tracer reads it, in the 3D view's material coordinates.
pub fn grid_of(material: &Material) -> Grid {
    #[expect(clippy::cast_possible_truncation, reason = "grid sizes fit u32")]
    let (columns, rows) = (material.columns as u32, material.rows as u32);
    let cells = material.heights.len();
    Grid {
        columns,
        rows,
        cell: material.cell,
        bottom: material.bottom,
        top: material.heights.clone(),
        under: if material.under.len() == cells {
            material.under.clone()
        } else {
            vec![]
        },
        paint: if material.paint.len() == cells && material.paint.iter().any(|&p| p != 0) {
            material.paint.clone()
        } else {
            vec![]
        },
    }
}

/// The 3D view's camera, seeing `material` as `orbit` and `framing` show it in `area`, as
/// the path tracer's: a picture of any size shows what `area` shows across its shorter side.
pub fn render_view(material: &Material, orbit: Orbit, framing: Framing, area: Rect) -> View {
    let camera = Camera::new(material, orbit, framing, area, None);
    let shorter = f64::from(area.width().min(area.height())).max(1.0);
    let scale = camera.scale.max(f64::MIN_POSITIVE);
    let pan = camera.centre - area.center();
    let three = |v: DVec3| v.to_array();
    View {
        middle: three(camera.middle),
        radius: camera.radius,
        right: three(orbit.to_world(DVec3::X)),
        up: three(orbit.to_world(DVec3::Y)),
        forward: three(-orbit.towards_viewer()),
        half: shorter / 2.0 / scale,
        pan: [f64::from(pan.x) / scale, -f64::from(pan.y) / scale],
        eye: camera.eye,
    }
}

#[cfg(test)]
#[allow(
    clippy::many_single_char_names,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "ray maths in its own letters, over a picture of whole pixels"
)]
mod tests {
    use super::*;
    use eframe::egui::{Pos2, Vec2};

    fn block() -> Material {
        let job = powerwhittle_core::document::Job {
            width: 120.0,
            height: 80.0,
            thickness: 20.0,
            ..Default::default()
        };
        let mut m = Material::new(&job, 60);
        // a pocket, so the block is not one flat top
        for r in 10..20 {
            for c in 10..30 {
                m.heights[r * m.columns + c] = -6.0;
            }
        }
        m
    }

    /// Every point the 3D view shows at a spot in its area lies on the path tracer's ray
    /// through the same spot of a picture the area's size: the picture is framed as the view.
    #[test]
    fn the_picture_is_framed_as_the_3d_view() {
        let m = block();
        let area = Rect::from_min_size(Pos2::new(30.0, 50.0), Vec2::new(640.0, 400.0));
        let tilted = Orbit::default();
        for (orbit, framing) in [
            (Orbit::TOP, Framing::default()),
            (
                tilted,
                Framing {
                    zoom: 1.7,
                    pan: Vec2::new(40.0, -25.0),
                    ..Framing::default()
                },
            ),
            (
                Orbit::FRONT,
                Framing {
                    perspective: true,
                    zoom: 0.8,
                    pan: Vec2::new(-12.0, 30.0),
                    ..Framing::default()
                },
            ),
            (
                tilted,
                Framing {
                    perspective: true,
                    ..Framing::default()
                },
            ),
        ] {
            let camera = Camera::new(&m, orbit, framing, area, None);
            let view = render_view(&m, orbit, framing, area);
            for p in [
                DVec3::new(0.0, 0.0, 0.0),
                DVec3::new(120.0, 80.0, -20.0),
                DVec3::new(30.0, 25.0, -6.0),
                DVec3::new(90.0, 10.0, 0.0),
            ] {
                let at = camera.screen(p) - area.min;
                #[expect(clippy::cast_possible_truncation, reason = "the area's size")]
                let (w, h) = (area.width() as u32, area.height() as u32);
                let (o, d) = view.ray(w, h, f64::from(at.x), f64::from(at.y));
                let (o, d) = (DVec3::from(o), DVec3::from(d));
                // how far `p` is off the ray
                let off = (p - o) - d * (p - o).dot(d);
                assert!(
                    off.length() < 0.05,
                    "{p} is {} mm off the ray ({orbit:?}, {framing:?})",
                    off.length()
                );
            }
        }
    }

    #[test]
    fn the_grid_keeps_the_material_s_heights_underside_and_paint() {
        let mut m = block();
        let flat = grid_of(&m);
        assert_eq!((flat.columns, flat.rows), (60, 40));
        assert_eq!(flat.top, m.heights);
        assert!(flat.under.is_empty() && flat.paint.is_empty());
        m.under = vec![m.bottom; m.heights.len()];
        m.paint = vec![0; m.heights.len()];
        m.paint[3] = 0x0100_ff00;
        let both = grid_of(&m);
        assert_eq!(both.under.len(), m.heights.len());
        assert_eq!(both.paint[3], 0x0100_ff00);
    }

    /// The path tracer's wood grain is the 3D view's: the same drifts, bunches and depth.
    #[test]
    fn the_grain_is_the_3d_view_s() {
        use powerwhittle_final_render::scene as s;
        assert_eq!(s::GRAIN_DRIFTS, super::super::GRAIN_DRIFTS);
        assert_eq!(s::GRAIN_BUNCHES, super::super::GRAIN_BUNCHES);
        assert_eq!(s::GRAIN_SHARPNESS, super::super::GRAIN_SHARPNESS);
        assert_eq!(s::GRAIN_DEPTH_SHIFT, super::super::GRAIN_DEPTH_SHIFT);
    }
}
