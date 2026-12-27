//! The blade along a toolpath turned by the knife axis: on its cuts, spaced out on screen,
//! a small blade seen from above, its point the way the blade faces there, and an arrow
//! ahead of it the way the knife travels.

use egui::{Color32, Pos2, Rect, Shape, Stroke, Vec2};
use powerwhittle_core::geometry::Point;
use powerwhittle_core::toolpath::{MoveKind, Toolpath};

/// Screen points between blades, at least.
const SPACING: f32 = 48.0;

/// Blades the size `size` in `colour` along `toolpath`'s cuts, each with its arrow (none
/// when its knife does not turn with the knife axis), placed by `view_transform`, only those
/// inside `view`.
pub(super) fn blade_marks(
    toolpath: &Toolpath,
    view_transform: super::ViewTransform,
    size: f32,
    colour: Color32,
    view: Rect,
) -> Vec<Shape> {
    if toolpath.knife.len() != toolpath.moves.len() {
        return vec![];
    }
    let mut shapes = vec![];
    let mut since = SPACING;
    for (i, pair) in toolpath.moves.windows(2).enumerate() {
        let (was, m) = (&pair[0], &pair[1]);
        if m.kind != MoveKind::Cut {
            continue;
        }
        let screen = |p: Point| view_transform.to_screen(p);
        let (start, end) = (screen(was.to.truncate()), screen(m.to.truncate()));
        since += start.distance(end);
        // half way along the cut, so the blade and its arrow lie on it
        let travel = (end - start).normalized();
        let point = start + (end - start) * 0.5 + travel * size * 0.5;
        if since < SPACING || !view.contains(point) {
            continue;
        }
        since = 0.0;
        // screen y runs down, so the blade's counterclockwise angle turns the other way there
        let angle = super::to_f32(toolpath.knife[i + 1].to_radians());
        let along = Vec2::new(angle.cos(), -angle.sin());
        shapes.push(blade(point, along, size, colour));
        shapes.push(head(
            point + travel * size * 1.8,
            travel,
            size * 0.6,
            colour,
        ));
    }
    shapes
}

/// A blade seen from above with its point at `point`, facing `along`: a long, thin wedge.
fn blade(point: Pos2, along: Vec2, size: f32, colour: Color32) -> Shape {
    let wing = along.rot90() * size * 0.18;
    let back = point - along * size;
    Shape::convex_polygon(vec![point, back + wing, back - wing], colour, Stroke::NONE)
}

/// An arrow head with its tip at `tip`, pointing along `along`.
fn head(tip: Pos2, along: Vec2, size: f32, colour: Color32) -> Shape {
    let wing = along.rot90() * size * 0.5;
    let back = tip - along * size;
    Shape::convex_polygon(vec![tip, back + wing, back - wing], colour, Stroke::NONE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::glam::DVec3;
    use powerwhittle_core::toolpath::Move;

    fn moving(to: [f64; 3], kind: MoveKind) -> Move {
        Move {
            kind,
            to: DVec3::from_array(to),
        }
    }

    fn knife_toolpath(moves: Vec<Move>, knife: Vec<f64>) -> Toolpath {
        Toolpath {
            name: "Knife".into(),
            strategy: "drag_knife_toolpath".into(),
            params: serde_json::json!({}),
            tool: powerwhittle_core::toolpath::Tool::default(),
            power: vec![],
            stale: false,
            group: None,
            vectors: vec![],
            moves,
            visible: true,
            drill_bank: None,
            fallbacks: vec![],
            feeds: vec![],
            across: vec![],
            knife,
        }
    }

    #[test]
    fn blade_marks_point_the_way_the_blade_faces_and_only_with_the_knife_axis() {
        let moves = vec![
            moving([0.0, 0.0, -1.0], MoveKind::Plunge),
            moving([100.0, 0.0, -1.0], MoveKind::Cut),
            moving([100.0, 100.0, -1.0], MoveKind::Cut),
        ];
        let mut t = knife_toolpath(moves, vec![]);
        let screen = super::super::ViewTransform {
            origin: Pos2::ZERO,
            scale: 1.0,
        };
        let view = Rect::from_min_max(Pos2::new(-500.0, -500.0), Pos2::new(500.0, 500.0));
        assert_eq!(blade_marks(&t, screen, 8.0, Color32::RED, view).len(), 0);
        t.knife = vec![0.0, 0.0, 90.0];
        let shapes = blade_marks(&t, screen, 8.0, Color32::RED, view);
        assert_eq!(shapes.len(), 4, "a blade and an arrow at each of two cuts");
        let points = |s: &Shape| {
            let Shape::Path(p) = s else { panic!("a path") };
            p.points.clone()
        };
        // facing +X along +X: the blade's point ahead of its back, the arrow ahead of both
        let (blade, arrow) = (points(&shapes[0]), points(&shapes[1]));
        assert!(blade[0].x > blade[1].x, "point first: {blade:?}");
        assert!(
            (blade[1].y - blade[2].y).abs() < 8.0 * 0.5,
            "thin: {blade:?}"
        );
        assert!(arrow[0].x > blade[0].x, "the arrow leads: {arrow:?}");
        // facing +Y along +Y: up the screen (smaller y)
        let (blade, arrow) = (points(&shapes[2]), points(&shapes[3]));
        assert!(blade[0].y < blade[1].y, "point first: {blade:?}");
        assert!(arrow[0].y < blade[0].y, "the arrow leads: {arrow:?}");
    }

    #[test]
    fn the_arrow_shows_the_way_the_knife_travels_and_the_blade_the_way_c_turned_it() {
        let moves = vec![
            moving([0.0, 0.0, -1.0], MoveKind::Plunge),
            moving([100.0, 0.0, -1.0], MoveKind::Cut),
        ];
        let mut t = knife_toolpath(moves, vec![0.0, 180.0]);
        let screen = super::super::ViewTransform {
            origin: Pos2::ZERO,
            scale: 1.0,
        };
        let view = Rect::from_min_max(Pos2::new(-500.0, -500.0), Pos2::new(500.0, 500.0));
        // a blade turned backwards (a wrong blade zero) is seen against the arrow
        let shapes = blade_marks(&t, screen, 8.0, Color32::RED, view);
        let Shape::Path(blade) = &shapes[0] else {
            panic!()
        };
        let Shape::Path(arrow) = &shapes[1] else {
            panic!()
        };
        assert!(blade.points[0].x < blade.points[1].x, "{:?}", blade.points);
        assert!(arrow.points[0].x > blade.points[1].x, "{:?}", arrow.points);
        t.knife = vec![0.0, 0.0];
        assert_eq!(blade_marks(&t, screen, 8.0, Color32::RED, view).len(), 2);
    }
}
