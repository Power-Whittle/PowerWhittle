//! Draw Arc and Draw Curve clicked out in the 2D view.

use super::*;
use powerwhittle_core::geometry::Segment;

fn clicking(tool: &str) -> Harness {
    let mut h = Harness::new();
    h.given_options(|o| o.snapping.smart_snapping = false);
    h.given_options(|o| o.snapping.geometry_snapping = false);
    h.invoke(tool);
    h.frame(vec![]);
    h
}

fn click(h: &mut Harness, x: f64, y: f64) {
    let at = h.at(x, y);
    h.click(at, Modifiers::NONE);
}

#[test]
fn three_clicks_draw_an_arc_through_the_third_and_the_tool_stays_open() {
    let mut h = clicking("draw_arc");
    click(&mut h, 20.0, 20.0);
    click(&mut h, 60.0, 20.0);
    assert!(h.doc().vectors.is_empty(), "two clicks make nothing yet");
    click(&mut h, 40.0, 40.0);
    let path = h.doc().vectors.values().last().expect("an arc drawn");
    assert!(
        matches!(path.segments[..], [Segment::Arc { .. }]),
        "{path:?}"
    );
    let ends = [path.start, path.segments[0].end()];
    for p in [Point::new(20.0, 20.0), Point::new(60.0, 20.0)] {
        assert!(
            ends.iter().any(|e| e.distance(p) < 0.5),
            "{ends:?} has {p:?}"
        );
    }
    assert_eq!(h.form_id(), Some("draw_arc"), "ready for the next");
}

#[test]
fn c_draws_an_arc_by_its_centre() {
    let mut h = clicking("draw_arc");
    h.frame(vec![key(Key::C)]);
    click(&mut h, 50.0, 50.0);
    click(&mut h, 70.0, 50.0);
    click(&mut h, 50.0, 90.0);
    let path = h.doc().vectors.values().last().expect("an arc drawn");
    assert!(
        path.start.distance(Point::new(70.0, 50.0)) < 0.5,
        "{path:?}"
    );
    assert!(path.segments[0].end().distance(Point::new(50.0, 70.0)) < 0.5);
}

#[test]
fn a_curve_is_clicked_point_by_point_and_finished_with_space() {
    let mut h = clicking("draw_curve");
    click(&mut h, 10.0, 10.0);
    click(&mut h, 40.0, 50.0);
    click(&mut h, 70.0, 10.0);
    // Backspace takes the last back, another click puts one elsewhere
    h.frame(vec![key(Key::Backspace)]);
    click(&mut h, 80.0, 30.0);
    h.frame(vec![key(Key::Space)]);
    let path = h.doc().vectors.values().last().expect("a curve drawn");
    assert!(!path.closed);
    assert_eq!(path.segments.len(), 2);
    assert!(
        path.segments
            .iter()
            .all(|s| matches!(s, Segment::Cubic { .. }))
    );
    assert!(path.segments[1].end().distance(Point::new(80.0, 30.0)) < 0.5);
}

#[test]
fn clicking_a_curves_first_point_closes_it_and_double_clicking_the_last_ends_it() {
    let mut h = clicking("draw_curve");
    click(&mut h, 10.0, 10.0);
    click(&mut h, 50.0, 10.0);
    click(&mut h, 30.0, 40.0);
    click(&mut h, 10.0, 10.0);
    let closed = h.doc().vectors.values().last().expect("a curve drawn");
    assert!(closed.closed);
    click(&mut h, 100.0, 100.0);
    let (a, b) = (h.at(140.0, 100.0), h.at(140.0, 100.0));
    h.click(a, Modifiers::NONE);
    h.double_click(b);
    assert_eq!(h.doc().vectors.len(), 2);
    let open = h.doc().vectors.values().last().unwrap();
    assert!(!open.closed);
    assert_eq!(open.segments.len(), 1);
}

#[test]
fn dragging_out_an_arc_shows_it_while_the_drag_goes_on() {
    let h = clicking("draw_arc");
    let drag = Drag {
        start: Point::new(10.0, 10.0),
        end: Point::new(50.0, 10.0),
        from_center: false,
        constrain: false,
    };
    let shown = h.clicked_overlay(Some(Gesture::Dragging(drag)), drag.end);
    assert!(
        shown.iter().any(|p| p.start.distance(drag.start) < 1e-6
            || p.segments
                .last()
                .is_some_and(|s| s.end().distance(drag.start) < 1e-6)),
        "the arc follows the drag: {shown:?}"
    );
}

#[test]
fn after_the_first_click_the_arc_and_curve_run_on_to_the_pointer() {
    for tool in ["draw_arc", "draw_curve"] {
        let mut h = clicking(tool);
        click(&mut h, 10.0, 10.0);
        let shown = h.clicked_overlay(None, Point::new(40.0, 30.0));
        assert_eq!(shown.len(), 1, "{tool}: {shown:?}");
        let end = shown[0].segments.last().unwrap().end();
        assert!(
            end.distance(Point::new(40.0, 30.0)) < 1e-6,
            "{tool}: {end:?}"
        );
    }
}

#[test]
fn a_selected_arc_shows_its_own_handles_and_dragging_one_reshapes_it() {
    let mut h = Harness::new();
    h.given_options(|o| o.snapping.smart_snapping = false);
    h.given_options(|o| o.snapping.geometry_snapping = false);
    // a half circle over the top, from (60, 50) round to (40, 50)
    let arc = serde_json::json!({
        "center": { "x": 50.0, "y": 50.0 }, "radius": 10.0, "start_angle": 0.0, "end_angle": 180.0
    });
    h.run("draw_arc", &arc).unwrap();
    h.close_form();
    h.frame(vec![]);
    let id = *h.doc().vectors.keys().next().unwrap();
    assert_eq!(h.doc().selection.iter().copied().collect::<Vec<_>>(), [id]);
    // the bend, at the top, pulled up: a taller arc on the same ends
    let (from, to) = (h.at(50.0, 60.0), h.at(50.0, 70.0));
    h.drag(from, to);
    let path = &h.doc().vectors[&id];
    let ends = [path.start, path.segments[0].end()];
    assert!(ends[0].distance(Point::new(60.0, 50.0)) < 0.5, "{path:?}");
    assert!(ends[1].distance(Point::new(40.0, 50.0)) < 0.5, "{path:?}");
    let Segment::Arc { center, .. } = path.segments[0] else {
        panic!("still an arc: {path:?}")
    };
    // through (60, 50), (40, 50) and (50, 70): centre at y = 57.5, radius 12.5
    assert!(center.distance(Point::new(50.0, 57.5)) < 0.5, "{center:?}");
    // the same drag on a corner of the box it once had moves nothing (no box)
    assert!(!h.on_box_handle(Point::new(40.0, 60.0)), "no box on an arc");
}

#[test]
fn dragging_a_curve_point_pulls_its_handle_out_live_and_shapes_the_curve() {
    let mut h = clicking("draw_curve");
    click(&mut h, 10.0, 10.0);
    // pulling the second point's handle: the handle line shows, through the point
    let drag = Drag {
        start: Point::new(40.0, 10.0),
        end: Point::new(50.0, 20.0),
        from_center: false,
        constrain: false,
    };
    let shown = h.clicked_overlay(Some(Gesture::Dragging(drag)), drag.end);
    let handle = shown.last().expect("its handle shows");
    assert!(
        handle.start.distance(Point::new(30.0, 0.0)) < 1e-6,
        "{handle:?}"
    );
    assert_eq!(handle.segments.last().unwrap().end(), drag.end);
    let (from, to) = (h.at(40.0, 10.0), h.at(50.0, 20.0));
    h.drag(from, to);
    click(&mut h, 70.0, 10.0);
    h.frame(vec![key(Key::Space)]);
    let path = h.doc().vectors.values().last().expect("a curve drawn");
    let [Segment::Cubic { c2, .. }, Segment::Cubic { c1, .. }] = path.segments[..] else {
        panic!("two Béziers: {path:?}");
    };
    assert!(
        c1.distance(Point::new(50.0, 20.0)) < 0.5,
        "leaves along it: {c1:?}"
    );
    assert!(
        c2.distance(Point::new(30.0, 0.0)) < 0.5,
        "arrives along its mirror: {c2:?}"
    );
}

#[test]
fn in_node_edit_a_dragged_handle_redraws_its_curve_live_and_alt_moves_one_side() {
    let mut h = clicking("draw_curve");
    click(&mut h, 10.0, 10.0);
    let (from, to) = (h.at(40.0, 10.0), h.at(50.0, 20.0));
    h.drag(from, to);
    click(&mut h, 70.0, 10.0);
    h.frame(vec![key(Key::Space)]);
    h.close_form();
    h.invoke("node_edit");
    h.frame(vec![]);
    let node = Point::new(40.0, 10.0);
    let near =
        |handles: &[(Point, Point)], p: Point| handles.iter().any(|(_, q)| q.distance(p) < 0.01);
    let drag = Drag {
        start: Point::new(50.0, 20.0),
        end: Point::new(40.0, 30.0),
        from_center: false,
        constrain: false,
    };
    let crate::view2d::Overlay::Nodes {
        moving, handles, ..
    } = h.node_overlay(Some(Gesture::Dragging(drag)), 1.0)
    else {
        panic!("the node overlay")
    };
    assert_eq!(
        moving.len(),
        1,
        "the curve as it would be, while the drag goes on"
    );
    assert!(near(&handles, drag.end), "the handle follows: {handles:?}");
    // the other side turns with it, in line, keeping its own length (about 14.1)
    let other = node + (node - drag.end).normalize() * 200f64.sqrt();
    assert!(near(&handles, other), "{handles:?}");
    // Alt: that side alone
    let alone = Drag {
        from_center: true,
        ..drag
    };
    let crate::view2d::Overlay::Nodes { handles, .. } =
        h.node_overlay(Some(Gesture::Dragging(alone)), 1.0)
    else {
        panic!("the node overlay")
    };
    assert!(
        near(&handles, drag.end) && near(&handles, Point::new(30.0, 0.0)),
        "{handles:?}"
    );
}
