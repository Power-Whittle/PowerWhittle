//! Node Edit's drags on a curve's handles and on its spans, each one step to undo, and Keep
//! Bezier Tangency on the node menu.

use super::*;
use powerwhittle_core::geometry::Segment;
use powerwhittle_core::nodes::{
    Handle, handles, nearest_on_span, node_near, nodes, smooth_node, span_near, span_to_bezier,
};

/// A 200 by 100 rectangle from (10, 50), selected, in Node Edit: big enough that the middle
/// of a side is well out of a press's reach of its corners and handles.
fn rectangle_in_node_edit(h: &mut Harness) -> EntityId {
    h.rectangle(10.0, 50.0, 200.0, 100.0);
    let id = *h.doc().selection.iter().next().unwrap();
    h.invoke("node_edit");
    id
}

/// The rectangle's bottom side, which runs from (10, 50) to (210, 50).
fn bottom_side(h: &Harness, id: EntityId) -> usize {
    span_near(&h.doc().vectors[&id], Point::new(110.0, 50.0), 1.0).expect("the bottom side")
}

/// The rectangle's corner at (210, 50) made smooth (Smooth Point): the sides either side
/// curves with their handles in line through it.
fn smooth_corner(h: &mut Harness, id: EntityId) -> Point {
    let corner = Point::new(210.0, 50.0);
    let path = h.doc().vectors[&id].clone();
    let k = node_near(&path, corner, 1e-6).expect("a corner there");
    let smooth = smooth_node(&path, k).expect("smoothable");
    h.given_document(|d| {
        d.vectors.insert(id, smooth);
    });
    corner
}

/// The handles at `node`, the bottom side's first (it is the one left of the corner).
fn handles_at(h: &Harness, id: EntityId, node: Point) -> Vec<Handle> {
    let mut at: Vec<Handle> = handles(&h.doc().vectors[&id])
        .into_iter()
        .filter(|g| g.node.distance(node) < 1e-9)
        .collect();
    at.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
    at
}

/// Whether the two handles at a node point opposite ways through it.
fn in_line(pair: &[Handle]) -> bool {
    let [a, b] = pair else {
        panic!("two handles at the node: {pair:?}")
    };
    ((a.at - a.node).normalize() + (b.at - b.node).normalize()).length() < 1e-6
}

/// Asserts a press at `at` lands on the span alone: out of reach of every node and handle of
/// the vector, as the 2D view reckons reach (half a button's height).
fn on_the_span_alone(h: &Harness, id: EntityId, at: Point) {
    let mm = f64::from(h.at(1.0, 0.0).x - h.at(0.0, 0.0).x);
    let reach = f64::from(h.ctx.global_style().spacing.interact_size.y / 2.0) / mm;
    let path = &h.doc().vectors[&id];
    let mut points = nodes(path);
    points.extend(handles(path).iter().map(|g| g.at));
    assert!(
        points.iter().all(|p| p.distance(at) > reach),
        "{at} is within {reach} mm of a node or handle"
    );
}

fn no_snapping(h: &mut Harness) {
    h.given_options(|o| {
        o.snapping.smart_snapping = false;
        o.snapping.geometry_snapping = false;
        o.snapping.snap_to_grid = false;
    });
}

#[test]
fn a_handle_drag_is_one_step_to_undo() {
    let mut h = Harness::new();
    let id = rectangle_in_node_edit(&mut h);
    let corner = smooth_corner(&mut h, id);
    no_snapping(&mut h);
    let before = h.doc().vectors[&id].clone();
    let steps = h.undo_steps();
    let handle = handles_at(&h, id, corner)[0].at;
    h.drag(h.at(handle.x, handle.y), h.at(handle.x, handle.y + 20.0));
    assert_ne!(h.doc().vectors[&id], before, "the handle moved");
    assert_eq!(h.undo_steps(), steps + 1, "one step for the whole drag");
    h.undo();
    assert_eq!(h.doc().vectors[&id], before, "one undo takes the drag back");
}

#[test]
fn dragging_a_straight_side_moves_it_whole_in_one_step() {
    let mut h = Harness::new();
    let id = rectangle_in_node_edit(&mut h);
    no_snapping(&mut h);
    let before = h.doc().vectors[&id].clone();
    let steps = h.undo_steps();
    on_the_span_alone(&h, id, Point::new(60.0, 50.0));
    h.drag(h.at(60.0, 50.0), h.at(60.0, 70.0));
    let mut corners = nodes(&h.doc().vectors[&id]);
    corners.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let near = |p: Point, x: f64, y: f64| p.distance(Point::new(x, y)) < 0.5;
    assert!(
        near(corners[0], 10.0, 70.0) && near(corners[1], 210.0, 70.0),
        "the bottom went up whole: {corners:?}"
    );
    assert!(
        near(corners[2], 10.0, 150.0) && near(corners[3], 210.0, 150.0),
        "the top stayed: {corners:?}"
    );
    assert!(
        h.doc().vectors[&id]
            .segments
            .iter()
            .all(|s| matches!(s, Segment::Line { .. })),
        "still straight"
    );
    assert_eq!(h.undo_steps(), steps + 1);
    h.undo();
    assert_eq!(h.doc().vectors[&id], before);
}

#[test]
fn dragging_a_curved_side_bends_it_with_snapping_left_on() {
    let mut h = Harness::new();
    let id = rectangle_in_node_edit(&mut h);
    let k = bottom_side(&h, id);
    let path = h.doc().vectors[&id].clone();
    h.given_document(|d| {
        d.vectors.insert(id, span_to_bezier(&path, k));
    });
    let corners = nodes(&h.doc().vectors[&id]);
    let steps = h.undo_steps();
    // pressed a quarter of the way along, snapping on as it starts: the press stays on the
    // side rather than going to a snap point near it
    on_the_span_alone(&h, id, Point::new(60.0, 50.0));
    h.drag(h.at(60.0, 50.0), h.at(60.0, 90.0));
    let path = &h.doc().vectors[&id];
    assert_eq!(nodes(path), corners, "the corners stay");
    let Segment::Cubic { c1, c2, .. } = path.segments[k] else {
        panic!("still a curve: {:?}", path.segments);
    };
    assert!(
        c1.y > 90.0 && c2.y > 50.0 && c2.y < c1.y,
        "it bent up, most near where it was pressed: {c1} {c2}"
    );
    assert_eq!(h.undo_steps(), steps + 1);
}

#[test]
fn a_press_on_a_side_that_does_not_move_changes_nothing() {
    let mut h = Harness::new();
    let id = rectangle_in_node_edit(&mut h);
    let steps = h.undo_steps();
    let at = Point::new(60.0, 50.0);
    h.app.node_drop(
        Drag {
            start: at,
            end: at,
            from_center: false,
            constrain: false,
        },
        false,
        1.0,
    );
    assert_eq!(h.undo_steps(), steps, "no step to undo");
    assert!(
        h.doc().selection.contains(&id),
        "still the one being edited"
    );
}

#[test]
fn keep_bezier_tangency_on_the_node_menu_turns_the_other_handle_or_leaves_it() {
    let mut h = Harness::new();
    let id = rectangle_in_node_edit(&mut h);
    let corner = smooth_corner(&mut h, id);
    no_snapping(&mut h);
    let target = h.node_target(corner, 1.0).expect("the corner");
    let item = |h: &Harness| leaf(&h.app.node_menu(&target), &["Keep Bezier Tangency"]).is_checked;
    assert!(item(&h), "on to start with");
    assert!(h.options().keep_bezier_tangency);
    // on: dragging the bottom side's handle up turns the right side's to stay in line
    let smooth = h.doc().vectors[&id].clone();
    let before = handles_at(&h, id, corner);
    let handle = before[0].at;
    h.drag(h.at(handle.x, handle.y), h.at(handle.x, handle.y + 20.0));
    let after = handles_at(&h, id, corner);
    assert_ne!(after[1].at, before[1].at, "the other handle turned");
    assert!(in_line(&after), "kept smooth: {after:?}");
    // off: the same drag leaves the other handle where it was, a corner now
    h.given_document(|d| {
        d.vectors.insert(id, smooth.clone());
    });
    h.choose(|app| app.node_menu(&target), &["Keep Bezier Tangency"]);
    assert!(!h.options().keep_bezier_tangency, "turned off");
    assert!(!item(&h), "shown off");
    h.drag(h.at(handle.x, handle.y), h.at(handle.x, handle.y + 20.0));
    let after = handles_at(&h, id, corner);
    assert_eq!(after[1].at, before[1].at, "the other handle stays put");
    assert!(!in_line(&after), "a corner now: {after:?}");
    // a span dragged with it off leaves the handle across the corner too: the bottom side
    // grabbed half way along
    let bottom = before[0].span;
    let (_, grab) = nearest_on_span(&smooth, bottom, Point::new(117.0, 32.0));
    h.given_document(|d| {
        d.vectors.insert(id, smooth.clone());
    });
    on_the_span_alone(&h, id, grab);
    h.drag(h.at(grab.x, grab.y), h.at(grab.x, grab.y + 20.0));
    let after = handles_at(&h, id, corner);
    assert_ne!(after[0].at, before[0].at, "the side bent");
    assert_eq!(
        after[1].at, before[1].at,
        "the right side's handle stays put"
    );
    // and with it on again, the span drag keeps the corner smooth
    h.choose(|app| app.node_menu(&target), &["Keep Bezier Tangency"]);
    assert!(h.options().keep_bezier_tangency);
    h.given_document(|d| {
        d.vectors.insert(id, smooth);
    });
    h.drag(h.at(grab.x, grab.y), h.at(grab.x, grab.y + 20.0));
    let after = handles_at(&h, id, corner);
    assert_ne!(after[0].at, before[0].at, "the side bent");
    assert_ne!(after[1].at, before[1].at, "the other handle turned");
    assert!(in_line(&after), "kept smooth: {after:?}");
}

#[test]
fn options_saved_before_keep_bezier_tangency_load_with_it_on() {
    let older = r#"{ "general": { "recent_file_list_size": 4 } }"#;
    let (older, _) = crate::options::Options::from_bytes(older.as_bytes());
    assert!(older.keep_bezier_tangency);
}

#[test]
fn alt_is_offered_over_a_curve_but_not_over_a_straight_side() {
    let mut h = Harness::new();
    let id = rectangle_in_node_edit(&mut h);
    let press = Point::new(60.0, 50.0);
    assert!(
        !h.app.curve_grab(press, 1.0),
        "a straight side: Alt does nothing"
    );
    let k = bottom_side(&h, id);
    let path = h.doc().vectors[&id].clone();
    h.given_document(|d| {
        d.vectors.insert(id, span_to_bezier(&path, k));
    });
    assert!(h.app.curve_grab(press, 1.0), "a curve: Alt bends it alone");
    assert!(
        !h.app.curve_grab(Point::new(10.0, 50.0), 1.0),
        "a node is no span"
    );
}
