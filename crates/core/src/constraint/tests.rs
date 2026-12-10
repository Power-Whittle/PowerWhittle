use super::*;
use crate::History;
use crate::testing::{document_with, square};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn ids(doc: &Document) -> Vec<EntityId> {
    doc.vectors.keys().copied().collect()
}

fn constrain(doc: &mut Document, history: &mut History, c: Vec<Constraint>) {
    let mut b = Change::builder(doc);
    b.set_constraints(c);
    history.apply(doc, b.finish()).unwrap();
}

fn move_by(doc: &mut Document, history: &mut History, id: EntityId, by: Point) {
    let mut b = Change::builder(doc);
    let path = doc.vectors[&id].transformed(&DAffine2::from_translation(by));
    b.replace(id, path);
    history.apply(doc, b.finish()).unwrap();
}

#[test]
fn a_line_end_snapped_to_a_corner_follows_the_square_when_it_moves() {
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::polyline(&[p(0.0, 0.0), p(30.0, 30.0)], false),
    ]);
    let [sq, line] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let to = Anchor::End {
        vector: sq,
        node: 2,
    };
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: line,
            pin: Pin::Node { node: 1 },
            to,
        }],
    );
    move_by(&mut doc, &mut h, sq, p(5.0, -3.0));
    assert_eq!(nodes(&doc.vectors[&line]), [p(0.0, 0.0), p(35.0, 27.0)]);
    assert_eq!(doc.constraints.len(), 1, "still kept");
    // undo takes the square and the line back together
    h.undo(&mut doc);
    assert_eq!(nodes(&doc.vectors[&line]), [p(0.0, 0.0), p(30.0, 30.0)]);
}

#[test]
fn a_line_moved_on_its_own_moves_freely_and_lets_go_of_its_snap() {
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::polyline(&[p(0.0, 0.0), p(30.0, 30.0)], false),
    ]);
    let [sq, line] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let to = Anchor::End {
        vector: sq,
        node: 2,
    };
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: line,
            pin: Pin::Node { node: 1 },
            to,
        }],
    );
    move_by(&mut doc, &mut h, line, p(-5.0, 0.0));
    assert_eq!(
        nodes(&doc.vectors[&line]),
        [p(-5.0, 0.0), p(25.0, 30.0)],
        "moved whole, not stretched"
    );
    assert_eq!(doc.constraints, [], "its snap let go");
    // the square moving no longer drags it
    move_by(&mut doc, &mut h, sq, p(5.0, 5.0));
    assert_eq!(nodes(&doc.vectors[&line]), [p(-5.0, 0.0), p(25.0, 30.0)]);
    // undo brings the tie back with the line
    h.undo(&mut doc);
    h.undo(&mut doc);
    assert_eq!(doc.constraints.len(), 1);
}

#[test]
fn a_shape_drawn_from_the_material_corner_moves_where_it_is_put() {
    let mut doc = document_with(vec![square(0.0, 0.0, 20.0)]);
    let [sq] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: sq,
            pin: Pin::Whole {
                offset: p(-10.0, -10.0),
            },
            to: Anchor::Material { corner: 0 },
        }],
    );
    move_by(&mut doc, &mut h, sq, p(30.0, 40.0));
    assert_eq!(
        doc.vectors[&sq].bounds().min,
        p(30.0, 40.0),
        "not sprung back"
    );
    assert_eq!(doc.constraints, []);
}

#[test]
fn a_shape_moved_with_what_it_snapped_to_keeps_its_snap() {
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::polyline(&[p(0.0, 0.0), p(30.0, 30.0)], false),
    ]);
    let [sq, line] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let to = Anchor::End {
        vector: sq,
        node: 2,
    };
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: line,
            pin: Pin::Node { node: 1 },
            to,
        }],
    );
    let by = DAffine2::from_translation(p(3.0, 4.0));
    let mut b = Change::builder(&doc);
    b.replace(sq, doc.vectors[&sq].transformed(&by));
    b.replace(line, doc.vectors[&line].transformed(&by));
    let change = b.finish();
    h.apply(&mut doc, change).unwrap();
    assert_eq!(
        doc.constraints.len(),
        1,
        "still on the corner, so still kept"
    );
}

#[test]
fn a_tangent_line_stays_tangent_when_the_circle_moves() {
    let mut doc = document_with(vec![
        Path::circle(p(50.0, 70.0), 10.0),
        Path::polyline(&[p(70.0, 70.0), p(55.0, 70.0 - 75.0_f64.sqrt())], false),
    ]);
    let [circle, line] = ids(&doc)[..] else {
        panic!()
    };
    let mut h = History::default();
    let to = Anchor::Tangent {
        vector: circle,
        span: 0,
    };
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: line,
            pin: Pin::Node { node: 1 },
            to,
        }],
    );
    move_by(&mut doc, &mut h, circle, p(0.0, 5.0));
    let [from, end] = nodes(&doc.vectors[&line])[..] else {
        panic!()
    };
    assert_eq!(from, p(70.0, 70.0), "the free end stays");
    let c = p(50.0, 75.0);
    assert!(
        (end.distance(c) - 10.0).abs() < 1e-9,
        "on the circle: {end}"
    );
    assert!((end - c).dot(end - from).abs() < 1e-6, "touching it: {end}");
}

#[test]
fn a_snap_that_can_no_longer_be_kept_is_let_go_with_a_note() {
    let mut doc = document_with(vec![
        Path::circle(p(50.0, 70.0), 10.0),
        Path::polyline(&[p(70.0, 70.0), p(55.0, 70.0 - 75.0_f64.sqrt())], false),
    ]);
    let [circle, line] = ids(&doc)[..] else {
        panic!()
    };
    let mut h = History::default();
    let to = Anchor::Tangent {
        vector: circle,
        span: 0,
    };
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: line,
            pin: Pin::Node { node: 1 },
            to,
        }],
    );
    // the circle moved over the line's free end: no line from inside can touch it
    let mut b = Change::builder(&doc);
    b.replace(circle, Path::circle(p(68.0, 70.0), 10.0));
    let change = keeping(&doc, b.finish());
    assert!(
        change.notes.iter().any(|n| n.contains("tangent")),
        "{:?}",
        change.notes
    );
    h.apply(&mut doc, change).unwrap();
    assert_eq!(doc.constraints, []);
}

#[test]
fn a_circle_drawn_on_a_corner_moves_whole_with_it_and_deleting_lets_go() {
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::circle(p(30.0, 30.0), 4.0),
    ]);
    let [sq, circle] = ids(&doc)[..] else {
        panic!()
    };
    let mut h = History::default();
    let made = pins(
        &doc.vectors[&circle],
        circle,
        &[(
            p(30.0, 30.0),
            Anchor::End {
                vector: sq,
                node: 2,
            },
        )],
        false,
    );
    assert_eq!(made.len(), 1);
    constrain(&mut doc, &mut h, made);
    move_by(&mut doc, &mut h, sq, p(-10.0, 0.0));
    let b = doc.vectors[&circle].bounds();
    assert!(
        b.center().distance(p(20.0, 30.0)) < 1e-9,
        "same size, moved: {b:?}"
    );
    assert!((b.size().x - 8.0).abs() < 1e-9);
    // the square deleted: the snap goes with it
    let mut c = Change::builder(&doc);
    c.remove(sq);
    let c = c.finish();
    h.apply(&mut doc, c).unwrap();
    assert_eq!(doc.constraints, []);
    h.undo(&mut doc);
    assert_eq!(doc.constraints.len(), 1, "undo brings it back");
}

#[test]
fn switching_sheets_keeps_the_snaps_of_what_is_put_away() {
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::polyline(&[p(0.0, 0.0), p(30.0, 30.0)], false),
    ]);
    let [sq, line] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let to = Anchor::End {
        vector: sq,
        node: 2,
    };
    let pin = Pin::Node { node: 1 };
    constrain(
        &mut doc,
        &mut h,
        vec![Constraint {
            vector: line,
            pin,
            to,
        }],
    );
    // the vectors go onto the sheet being left: removed here, kept there
    let mut sheets = doc.sheets.clone();
    sheets.push(crate::document::Sheet::new("Two", doc.job));
    for id in [sq, line] {
        let path = doc.vectors[&id].clone();
        let stored = crate::document::StoredVector {
            path,
            layer: None,
            group: None,
        };
        sheets[0].objects.vectors.insert(id, stored);
    }
    let mut c = Change::builder(&doc);
    for id in [sq, line] {
        c.remove(id);
    }
    c.set_sheets(sheets, 1);
    let c = c.finish();
    h.apply(&mut doc, c).unwrap();
    assert_eq!(doc.constraints.len(), 1, "kept for when the sheet is back");
}

#[test]
fn a_chain_of_snaps_follows_through() {
    // line a ends on the square's corner, line b ends on a's middle
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::polyline(&[p(0.0, 0.0), p(30.0, 30.0)], false),
        Path::polyline(&[p(0.0, 30.0), p(15.0, 15.0)], false),
    ]);
    let [sq, a, b] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    constrain(
        &mut doc,
        &mut h,
        vec![
            Constraint {
                vector: a,
                pin: Pin::Node { node: 1 },
                to: Anchor::End {
                    vector: sq,
                    node: 2,
                },
            },
            Constraint {
                vector: b,
                pin: Pin::Node { node: 1 },
                to: Anchor::Mid { vector: a, span: 0 },
            },
        ],
    );
    move_by(&mut doc, &mut h, sq, p(10.0, 10.0));
    assert_eq!(nodes(&doc.vectors[&a])[1], p(40.0, 40.0));
    assert_eq!(nodes(&doc.vectors[&b])[1], p(20.0, 20.0));
}

#[test]
fn a_line_end_on_a_material_corner_follows_a_bigger_material() {
    let mut doc = document_with(vec![Path::polyline(&[p(10.0, 10.0), p(0.0, 0.0)], false)]);
    let [line] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let top_right = material_points(doc.job.area())[1];
    let snapped = pins(
        &doc.vectors[&line],
        line,
        &[(p(0.0, 0.0), Anchor::Material { corner: 0 })],
        true,
    );
    constrain(&mut doc, &mut h, snapped);
    let mut job = doc.job;
    job.width += 100.0;
    let mut c = Change::builder(&doc);
    c.set_job(job);
    let c = c.finish();
    h.apply(&mut doc, c).unwrap();
    assert_eq!(nodes(&doc.vectors[&line])[1], doc.job.area().min);
    assert_ne!(top_right, material_points(doc.job.area())[1]);
}

#[test]
fn constraints_are_saved_with_the_job() {
    let mut doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        Path::circle(p(30.0, 30.0), 4.0),
    ]);
    let [sq, circle] = ids(&doc)[..] else {
        panic!()
    };
    doc.constraints = pins(
        &doc.vectors[&circle],
        circle,
        &[(
            p(30.0, 30.0),
            Anchor::End {
                vector: sq,
                node: 2,
            },
        )],
        false,
    );
    let back = crate::file::load_job(&crate::file::save_job(&doc)).unwrap();
    assert_eq!(back.constraints, doc.constraints);
    assert_eq!(back.constraint_marks(), [(0, p(30.0, 30.0), SnapKind::End)]);
}

#[test]
fn snapping_a_point_again_replaces_its_old_snap() {
    let pin = Pin::Node { node: 1 };
    let old = Constraint {
        vector: EntityId(1),
        pin,
        to: Anchor::Material { corner: 0 },
    };
    let other = Constraint {
        pin: Pin::Node { node: 0 },
        ..old
    };
    let new = Constraint {
        to: Anchor::Material { corner: 1 },
        ..old
    };
    assert_eq!(merged(&[old, other], vec![new]), [other, new]);
}

#[test]
fn a_shape_is_only_tied_to_snaps_on_it() {
    let circle = Path::circle(p(50.0, 50.0), 10.0);
    let to = Anchor::Material { corner: 0 };
    // a click that drew nothing, far from the circle typed in later: no tie
    assert_eq!(pins(&circle, EntityId(1), &[(p(0.0, 0.0), to)], false), []);
    // its centre, a point on its edge: tied
    for at in [
        p(50.0, 50.0),
        p(60.0, 50.0),
        p(50.0 + 50.0_f64.sqrt(), 50.0 + 50.0_f64.sqrt()),
    ] {
        assert_eq!(
            pins(&circle, EntityId(1), &[(at, to)], false).len(),
            1,
            "{at:?}"
        );
    }
}

#[test]
fn a_star_is_tied_to_a_snap_at_its_own_middle() {
    // a five-point star around (50, 50): the middle of its box is lower down
    let points: Vec<Point> = (0..10)
        .map(|k| {
            let r = if k % 2 == 0 { 20.0 } else { 8.0 };
            let a = std::f64::consts::FRAC_PI_2 + f64::from(k) * std::f64::consts::PI / 5.0;
            p(50.0 + r * a.cos(), 50.0 + r * a.sin())
        })
        .collect();
    let star = Path::polyline(&points, true);
    assert!(star.bounds().center().distance(p(50.0, 50.0)) > 0.1);
    let to = Anchor::Material { corner: 0 };
    let made = pins(&star, EntityId(1), &[(p(50.0, 50.0), to)], false);
    assert_eq!(made.len(), 1);
}

#[test]
fn tangent_and_perpendicular_need_the_line_before_the_point() {
    let line = Path::polyline(&[p(0.0, 0.0), p(10.0, 0.0)], false);
    let to = Anchor::Tangent {
        vector: EntityId(99),
        span: 0,
    };
    let made = pins(
        &line,
        EntityId(1),
        &[(p(0.0, 0.0), to), (p(10.0, 0.0), to)],
        true,
    );
    assert_eq!(made.len(), 1, "only the end the line runs to");
    assert_eq!(made[0].pin, Pin::Node { node: 1 });
    assert_eq!(pins(&line, EntityId(1), &[(p(0.0, 0.0), to)], false), []);
}

#[test]
fn a_line_end_on_a_circles_quarter_point_follows_it() {
    let mut doc = document_with(vec![
        Path::circle(p(50.0, 50.0), 10.0),
        Path::polyline(&[p(0.0, 0.0), p(50.0, 60.0)], false),
    ]);
    let [circle, line] = ids(&doc)[..] else {
        panic!()
    };
    let mut h = History::default();
    // the top of the circle is the first arc's 90° point
    let to = Anchor::Quadrant {
        vector: circle,
        span: 0,
        quarter: 1,
    };
    let made = pins(&doc.vectors[&line], line, &[(p(50.0, 60.0), to)], true);
    assert_eq!(made.len(), 1);
    constrain(&mut doc, &mut h, made);
    move_by(&mut doc, &mut h, circle, p(5.0, -5.0));
    let end = doc.vectors[&line].segments[0].end();
    assert!(end.distance(p(55.0, 55.0)) < 1e-9, "{end:?}");
    assert_eq!(doc.constraint_marks()[0].2, SnapKind::Quadrant);
    // saved and read back
    let json = serde_json::to_string(&doc.constraints).unwrap();
    let back: Vec<Constraint> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, doc.constraints);
}

#[test]
fn snaps_on_a_circle_stretched_into_an_ellipse_move_to_its_middle_and_ends() {
    let mut doc = document_with(vec![
        Path::circle(p(50.0, 50.0), 10.0),
        Path::polyline(&[p(0.0, 0.0), p(50.0, 50.0)], false),
        Path::polyline(&[p(0.0, 100.0), p(50.0, 60.0)], false),
    ]);
    let [circle, to_centre, to_top] = ids(&doc)[..] else {
        panic!()
    };
    let mut h = History::default();
    let centre = Anchor::Center {
        vector: circle,
        span: 0,
    };
    let top = Anchor::Quadrant {
        vector: circle,
        span: 0,
        quarter: 1,
    };
    let mut made = pins(
        &doc.vectors[&to_centre],
        to_centre,
        &[(p(50.0, 50.0), centre)],
        true,
    );
    made.extend(pins(
        &doc.vectors[&to_top],
        to_top,
        &[(p(50.0, 60.0), top)],
        true,
    ));
    assert_eq!(made.len(), 2);
    constrain(&mut doc, &mut h, made);
    // stretched about its middle, 1.5 across and 2 up: an ellipse of curves, no arcs
    let stretch = DAffine2::from_translation(p(50.0, 50.0))
        * DAffine2::from_scale(p(1.5, 2.0))
        * DAffine2::from_translation(p(-50.0, -50.0));
    let mut b = Change::builder(&doc);
    b.replace(circle, doc.vectors[&circle].transformed(&stretch));
    let stretched = b.finish();
    h.apply(&mut doc, stretched).unwrap();
    assert_eq!(
        doc.constraints.len(),
        2,
        "both snaps kept: {:?}",
        h.last_notes()
    );
    let end = |doc: &Document, id| doc.vectors[&id].segments[0].end();
    assert!(end(&doc, to_centre).distance(p(50.0, 50.0)) < 1e-9);
    assert!(
        end(&doc, to_top).distance(p(50.0, 70.0)) < 1e-9,
        "{:?}",
        end(&doc, to_top)
    );
    // and they go on following it
    move_by(&mut doc, &mut h, circle, p(5.0, -5.0));
    assert!(end(&doc, to_centre).distance(p(55.0, 45.0)) < 1e-9);
    assert!(end(&doc, to_top).distance(p(55.0, 65.0)) < 1e-9);
}
