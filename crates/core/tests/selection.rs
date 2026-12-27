use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point, Rect};
use powerwhittle_core::{Change, History};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// Square A at 0..10, circle B centered (50,50) r 10, line C from (100,0) to (120,20).
fn doc() -> Document {
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add(Path::polyline(
        &[p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)],
        true,
    ));
    c.add(Path::circle(p(50.0, 50.0), 10.0));
    c.add(Path::polyline(&[p(100.0, 0.0), p(120.0, 20.0)], false));
    doc.apply(&c.finish()).unwrap();
    doc
}

#[test]
fn undo_still_works_after_selecting_outside_the_history() {
    let mut doc = doc();
    let mut history = History::default();
    let draw = Change::add_and_select(&doc, Path::circle(p(0.0, 0.0), 1.0));
    history.apply(&mut doc, draw).unwrap();
    // a click elsewhere changes the selection without recording it
    let mut c = Change::builder(&doc);
    c.select([EntityId(1)]);
    doc.apply(&c.finish()).unwrap();
    assert!(
        history.undo(&mut doc),
        "undo must not trip over the changed selection"
    );
    assert_eq!(doc.vectors.len(), 3);
}

#[test]
fn pick_finds_the_path_under_the_pointer() {
    let doc = doc();
    assert_eq!(
        doc.pick(p(10.2, 5.0), 0.5),
        Some(EntityId(1)),
        "near the square's right edge"
    );
    assert_eq!(
        doc.pick(p(60.0, 50.0), 0.5),
        Some(EntityId(2)),
        "on the circle"
    );
    assert_eq!(
        doc.pick(p(110.0, 10.0), 0.5),
        Some(EntityId(3)),
        "on the line"
    );
}

#[test]
fn pick_ignores_the_empty_inside_of_shapes_and_far_points() {
    let doc = doc();
    assert_eq!(
        doc.pick(p(50.0, 50.0), 0.5),
        None,
        "center of the circle is not on it"
    );
    assert_eq!(doc.pick(p(200.0, 200.0), 0.5), None);
}

#[test]
fn window_selects_only_paths_fully_inside() {
    let doc = doc();
    let found = doc.window(Rect::new(p(-1.0, -1.0), p(55.0, 55.0)), false);
    assert_eq!(found, [EntityId(1)], "the circle sticks out past x 55");
}

#[test]
fn crossing_also_selects_paths_the_box_touches() {
    let doc = doc();
    let found = doc.window(Rect::new(p(-1.0, -1.0), p(55.0, 55.0)), true);
    assert_eq!(found, [EntityId(1), EntityId(2)]);
}

#[test]
fn crossing_does_not_select_a_shape_whose_hole_contains_the_box() {
    let doc = doc();
    let found = doc.window(Rect::new(p(48.0, 48.0), p(52.0, 52.0)), true);
    assert!(
        found.is_empty(),
        "a box inside the circle touches none of its edges"
    );
}

#[test]
fn a_vector_selector_takes_only_circles_or_only_circles_of_a_size() {
    use powerwhittle_core::selector::{Circles, ClosedKind, Selector};
    let mut doc = doc();
    let mut c = Change::builder(&doc);
    let small = c.add(Path::circle(p(80.0, 50.0), 3.0));
    doc.apply(&c.finish()).unwrap();
    let all = Selector::default().picked(&doc);
    assert_eq!(all.len(), 4, "the square, both circles and the line");
    let circles = Selector {
        closed_kind: ClosedKind::OnlyCircles,
        open_vectors: false,
        ..Selector::default()
    };
    assert_eq!(
        circles.picked(&doc).len(),
        2,
        "both circles, not the square"
    );
    let sized = Selector {
        circles: Circles::SelectCirclesMatching,
        diameter: 6.05,
        tolerance: 0.1,
        ..circles
    };
    assert_eq!(sized.picked(&doc), [small], "only the 6 mm circle");
}

#[test]
fn a_toolpaths_selector_can_take_the_circles_its_bit_fits() {
    use powerwhittle_core::selector::{Circles, ClosedKind, Selector};
    let mut doc = doc();
    let mut c = Change::builder(&doc);
    let small = c.add(Path::circle(p(80.0, 50.0), 3.0));
    doc.apply(&c.finish()).unwrap();
    let selector = Selector {
        closed_kind: ClosedKind::OnlyCircles,
        open_vectors: false,
        circles: Circles::MatchingBit,
        tolerance: 0.1,
        ..Selector::default()
    };
    let params = |diameter: f64| {
        serde_json::json!({
            "selector": serde_json::to_value(&selector).unwrap(),
            "tool": { "diameter": diameter },
        })
    };
    // the toolpath's own bit sets the size, and a new bit picks again
    let six = Selector::of(&params(6.0)).expect("a selector");
    assert_eq!(
        six.picked(&doc),
        [small],
        "only the 6 mm circle, for a 6 mm bit"
    );
    let three = Selector::of(&params(3.0)).expect("a selector");
    assert_eq!(three.picked(&doc), [], "no 3 mm circle");
    // without a bit (Edit ▸ Vector Selector) it matches nothing rather than guessing
    assert_eq!(selector.picked(&doc), []);
}
