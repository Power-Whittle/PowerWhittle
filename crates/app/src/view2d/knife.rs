//! The blade's direction along a toolpath turned by the knife axis: small arrow heads on its
//! cuts, spaced out on screen, each pointing the way the blade faces there.

use egui::{Color32, Pos2, Rect, Shape, Stroke, Vec2};
use powerwhittle_core::geometry::Point;
use powerwhittle_core::toolpath::{MoveKind, Toolpath};

/// Screen points between arrows, at least.
const SPACING: f32 = 48.0;

/// Arrows the size `size` in `colour` along `toolpath`'s cuts (none when its knife does not
/// turn with the knife axis), placed by `view_transform`, only those inside `view`.
pub(super) fn blade_arrows(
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
        if since < SPACING || !view.contains(end) {
            continue;
        }
        since = 0.0;
        // screen y runs down, so the blade's anticlockwise angle turns the other way there
        let angle = super::to_f32(toolpath.knife[i + 1].to_radians());
        let along = Vec2::new(angle.cos(), -angle.sin());
        shapes.push(head(end, along, size, colour));
    }
    shapes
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

    #[test]
    fn arrows_point_the_way_the_blade_faces_and_only_with_the_knife_axis() {
        let mut t = Toolpath {
            name: "Knife".into(),
            strategy: "drag_knife_toolpath".into(),
            params: serde_json::json!({}),
            tool: powerwhittle_core::toolpath::Tool::default(),
            power: vec![],
            stale: false,
            group: None,
            vectors: vec![],
            moves: vec![
                moving([0.0, 0.0, -1.0], MoveKind::Plunge),
                moving([100.0, 0.0, -1.0], MoveKind::Cut),
                moving([100.0, 100.0, -1.0], MoveKind::Cut),
            ],
            visible: true,
            drill_bank: None,
            fallbacks: vec![],
            feeds: vec![],
            across: vec![],
            knife: vec![],
        };
        let screen = super::super::ViewTransform {
            origin: Pos2::ZERO,
            scale: 1.0,
        };
        let view = Rect::from_min_max(Pos2::new(-500.0, -500.0), Pos2::new(500.0, 500.0));
        assert_eq!(blade_arrows(&t, screen, 8.0, Color32::RED, view).len(), 0);
        t.knife = vec![0.0, 0.0, 90.0];
        let shapes = blade_arrows(&t, screen, 8.0, Color32::RED, view);
        assert_eq!(shapes.len(), 2);
        let Shape::Path(up) = &shapes[1] else {
            panic!("a head")
        };
        // facing +Y: the tip is above (smaller screen y than) the back
        assert!(up.points[0].y < up.points[1].y, "{:?}", up.points);
    }
}
