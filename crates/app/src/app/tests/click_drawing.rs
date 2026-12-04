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
