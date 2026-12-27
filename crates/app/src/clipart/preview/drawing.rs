//! The preview of a drawing (a DXF): its lines, read as the Library would bring them into a
//! job, drawn dark on a white card so they show on a light or a dark theme alike.

use fmt_import_dxf::ImportDxf;
use image::RgbaImage;
use powerwhittle_core::Importer as _;
use powerwhittle_core::document::Document;
use powerwhittle_core::geometry::{Path as Vector, Rect};
use resvg::tiny_skia;

/// The kinds of drawing given a preview of their lines.
pub const DRAWINGS: [&str; 1] = ["dxf"];

/// The paths in drawing `bytes`, and the box around them; `None` if it has none.
fn paths(bytes: &[u8]) -> Option<(Vec<Vector>, Rect)> {
    let change = ImportDxf::import(&Document::default(), bytes).ok()?;
    let mut doc = Document::default();
    doc.apply(&change).ok()?;
    let paths: Vec<Vector> = doc.vectors.into_values().collect();
    let bounds =
        (paths.iter().map(Vector::bounds)).reduce(|a, b| a.include(b.min).include(b.max))?;
    Some((paths, bounds))
}

/// How big drawing `bytes` is: across, up, and no depth.
pub(super) fn size(bytes: &[u8]) -> Option<[f64; 3]> {
    let (_, b) = paths(bytes)?;
    Some([b.max.x - b.min.x, b.max.y - b.min.y, 0.0])
}

/// Drawing `bytes`, `pixels` square: its lines fitted inside a margin, the right way up; and
/// how big it is.
#[expect(clippy::cast_possible_truncation, reason = "pixel coordinates, small")]
pub(super) fn drawn(bytes: &[u8], pixels: u32) -> Option<(RgbaImage, [f64; 3])> {
    let (paths, bounds) = paths(bytes)?;
    let (wide, high) = (bounds.max.x - bounds.min.x, bounds.max.y - bounds.min.y);
    let side = f64::from(pixels);
    let margin = side * 0.08;
    let scale = (side - 2.0 * margin) / wide.max(high).max(1e-9);
    // centered, and y up as in the drawing (down on the screen)
    let (left, top) = ((side - wide * scale) / 2.0, (side - high * scale) / 2.0);
    let at = |p: powerwhittle_core::geometry::Point| {
        (
            (left + (p.x - bounds.min.x) * scale) as f32,
            (side - top - (p.y - bounds.min.y) * scale) as f32,
        )
    };
    let mut pixmap = tiny_skia::Pixmap::new(pixels, pixels)?;
    pixmap.fill(tiny_skia::Color::WHITE);
    let mut lines = tiny_skia::PathBuilder::new();
    // fine enough that a curve looks smooth at this size
    let tolerance = 0.5 / scale;
    for path in &paths {
        let points = path.flatten(tolerance);
        let Some((&first, rest)) = points.split_first() else {
            continue;
        };
        let (across, down) = at(first);
        lines.move_to(across, down);
        for &p in rest {
            let (across, down) = at(p);
            lines.line_to(across, down);
        }
        if path.closed {
            lines.close();
        }
    }
    let lines = lines.finish()?;
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(30, 30, 30, 255);
    paint.anti_alias = true;
    let stroke = tiny_skia::Stroke {
        width: (side as f32 / 128.0).max(1.0),
        ..tiny_skia::Stroke::default()
    };
    pixmap.stroke_path(
        &lines,
        &paint,
        &stroke,
        tiny_skia::Transform::identity(),
        None,
    );
    let image = RgbaImage::from_raw(pixels, pixels, pixmap.take())?;
    Some((image, [wide, high, 0.0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rectangle 40 across and 20 up, as a DXF of four lines.
    fn dxf() -> Vec<u8> {
        let line = |a: (u32, u32), b: (u32, u32)| {
            format!(
                "0\nLINE\n8\n0\n10\n{}\n20\n{}\n30\n0\n11\n{}\n21\n{}\n31\n0\n",
                a.0, a.1, b.0, b.1
            )
        };
        let lines: String = [
            ((0, 0), (40, 0)),
            ((40, 0), (40, 20)),
            ((40, 20), (0, 20)),
            ((0, 20), (0, 0)),
        ]
        .into_iter()
        .map(|(a, b)| line(a, b))
        .collect();
        format!("0\nSECTION\n2\nENTITIES\n{lines}0\nENDSEC\n0\nEOF\n").into_bytes()
    }

    #[test]
    fn a_dxf_is_drawn_dark_on_white_and_measured() {
        let (image, size) = drawn(&dxf(), 128).unwrap();
        assert_eq!(size, [40.0, 20.0, 0.0]);
        let dark = image.pixels().filter(|p| p.0[0] < 100).count();
        assert!(dark > 100, "its lines are drawn: {dark} dark pixels");
        assert_eq!(
            image.get_pixel(1, 1).0,
            [255, 255, 255, 255],
            "on a white card"
        );
        assert_eq!(super::size(&dxf()), Some([40.0, 20.0, 0.0]));
        assert!(drawn(b"not a drawing", 128).is_none());
    }
}
