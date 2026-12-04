//! Rules between shapes that hold until freed, the snaps added for them, and the clash
//! check.

use super::*;
use crate::History;
use crate::testing::document_with;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn ids(doc: &Document) -> Vec<EntityId> {
    doc.vectors.keys().copied().collect()
}

fn line(a: Point, b: Point) -> Path {
    Path::polyline(&[a, b], false)
}

fn add(doc: &mut Document, h: &mut History, c: Constraint) {
    can_add(doc, &c).expect("no clash");
    let mut kept = doc.constraints.clone();
    kept.push(c);
    let mut b = Change::builder(doc);
    b.set_constraints(kept);
    h.apply(doc, b.finish()).unwrap();
}

fn replace(doc: &mut Document, h: &mut History, id: EntityId, path: Path) {
    let mut b = Change::builder(doc);
    b.replace(id, path);
    h.apply(doc, b.finish()).unwrap();
}

fn move_by(doc: &mut Document, h: &mut History, id: EntityId, by: Point) {
    let path = doc.vectors[&id].transformed(&DAffine2::from_translation(by));
    replace(doc, h, id, path);
}

fn end(doc: &Document, id: EntityId) -> Point {
    *nodes(&doc.vectors[&id]).last().unwrap()
}

fn near(a: Point, b: Point) -> bool {
    a.distance(b) < 1e-6
}

#[test]
fn a_horizontal_line_stays_level_until_freed() {
    let mut doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 3.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let c = Constraint::horizontal(&doc.vectors[&l], l, 0).unwrap();
    add(&mut doc, &mut h, c);
    assert!(near(end(&doc, l), p(10.0, 0.0)), "levelled at once");
    // its start moved up: the end follows level
    replace(&mut doc, &mut h, l, line(p(0.0, 5.0), p(10.0, 0.0)));
    assert!(near(end(&doc, l), p(10.0, 5.0)), "{:?}", end(&doc, l));
    // moved whole it stays, and so does the rule
    move_by(&mut doc, &mut h, l, p(3.0, 3.0));
    assert_eq!(doc.constraints.len(), 1);
    assert_eq!(doc.constraint_marks()[0].2, SnapKind::Horizontal);
    // freed: it moves as it is put
    let mut b = Change::builder(&doc);
    b.set_constraints(vec![]);
    let freed = b.finish();
    h.apply(&mut doc, freed).unwrap();
    replace(&mut doc, &mut h, l, line(p(0.0, 0.0), p(10.0, 4.0)));
    assert!(near(end(&doc, l), p(10.0, 4.0)));
}

#[test]
fn a_vertical_line_stays_upright() {
    let mut doc = document_with(vec![line(p(0.0, 0.0), p(2.0, 10.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let c = Constraint::vertical(&doc.vectors[&l], l, 0).unwrap();
    add(&mut doc, &mut h, c);
    assert!(near(end(&doc, l), p(0.0, 10.0)));
}

#[test]
fn a_parallel_line_turns_with_its_partner_and_keeps_its_length() {
    let mut doc = document_with(vec![
        line(p(0.0, 0.0), p(10.0, 0.0)),
        line(p(0.0, 10.0), p(3.0, 14.0)),
    ]);
    let [a, b] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let c = Constraint::parallel(&doc.vectors[&b], b, 0, a, 0).unwrap();
    add(&mut doc, &mut h, c);
    assert!(near(end(&doc, b), p(5.0, 10.0)), "{:?}", end(&doc, b));
    replace(&mut doc, &mut h, a, line(p(0.0, 0.0), p(0.0, 10.0)));
    assert!(near(end(&doc, b), p(0.0, 15.0)), "{:?}", end(&doc, b));
}

#[test]
fn equal_lines_keep_the_same_length() {
    let mut doc = document_with(vec![
        line(p(0.0, 0.0), p(10.0, 0.0)),
        line(p(0.0, 10.0), p(3.0, 14.0)),
    ]);
    let [a, b] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let c = Constraint::equal_length(&doc.vectors[&b], b, 0, a, 0).unwrap();
    add(&mut doc, &mut h, c);
    assert!(near(end(&doc, b), p(6.0, 18.0)), "{:?}", end(&doc, b));
}

#[test]
fn equal_circles_keep_the_same_size_about_their_own_centres() {
    let mut doc = document_with(vec![
        Path::circle(p(0.0, 0.0), 10.0),
        Path::circle(p(50.0, 0.0), 5.0),
    ]);
    let [a, b] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    add(&mut doc, &mut h, Constraint::equal_radius(b, 0, a, 0));
    let bounds = doc.vectors[&b].bounds();
    assert!(near(bounds.center(), p(50.0, 0.0)));
    assert!((bounds.size().x - 20.0).abs() < 1e-6, "{bounds:?}");
    replace(&mut doc, &mut h, a, Path::circle(p(0.0, 0.0), 20.0));
    assert!((doc.vectors[&b].bounds().size().x - 40.0).abs() < 1e-6);
}

#[test]
fn a_concentric_circle_follows_and_springs_back_when_moved_on_its_own() {
    let mut doc = document_with(vec![
        Path::circle(p(0.0, 0.0), 10.0),
        Path::circle(p(50.0, 0.0), 5.0),
    ]);
    let [a, b] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    add(&mut doc, &mut h, Constraint::concentric(b, 0, a, 0));
    assert!(near(doc.vectors[&b].bounds().center(), p(0.0, 0.0)));
    move_by(&mut doc, &mut h, a, p(7.0, 7.0));
    assert!(near(doc.vectors[&b].bounds().center(), p(7.0, 7.0)));
    // held until freed: a move of its own does not let go
    move_by(&mut doc, &mut h, b, p(20.0, 0.0));
    assert!(near(doc.vectors[&b].bounds().center(), p(7.0, 7.0)));
    assert_eq!(doc.constraints.len(), 1);
}

#[test]
fn a_fixed_point_and_a_fixed_shape_stay_put() {
    let mut doc = document_with(vec![
        line(p(0.0, 0.0), p(10.0, 0.0)),
        crate::testing::square(30.0, 30.0, 10.0),
    ]);
    let [l, sq] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let c = Constraint::fixed_point(&doc.vectors[&l], l, 1).unwrap();
    add(&mut doc, &mut h, c);
    let c = Constraint::fixed_shape(&doc.vectors[&sq], sq);
    add(&mut doc, &mut h, c);
    replace(&mut doc, &mut h, l, line(p(0.0, 0.0), p(20.0, 5.0)));
    assert!(near(end(&doc, l), p(10.0, 0.0)), "the fixed end stayed");
    move_by(&mut doc, &mut h, sq, p(5.0, 0.0));
    assert!(near(doc.vectors[&sq].bounds().center(), p(35.0, 35.0)));
}

#[test]
fn rules_are_saved_with_the_job_and_old_jobs_load_unchanged() {
    let mut doc = document_with(vec![
        line(p(0.0, 0.0), p(10.0, 0.0)),
        Path::circle(p(30.0, 30.0), 4.0),
        Path::circle(p(30.0, 30.0), 8.0),
    ]);
    let [l, c1, c2] = ids(&doc)[..] else { panic!() };
    let path = doc.vectors[&l].clone();
    doc.constraints = vec![
        Constraint::horizontal(&path, l, 0).unwrap(),
        Constraint::fixed_point(&path, l, 0).unwrap(),
        Constraint::concentric(c2, 0, c1, 0),
        Constraint::equal_radius(c1, 0, c2, 0),
        Constraint::fixed_shape(&doc.vectors[&c1], c1),
    ];
    let back = crate::file::load_job(&crate::file::save_job(&doc)).unwrap();
    assert_eq!(back.constraints, doc.constraints);
    // a kept snap as jobs saved it before the rules came
    let old = serde_json::json!({
        "vector": l.0, "pin": { "pin": "node", "node": 1 },
        "to": { "on": "end", "vector": c1.0, "node": 0 }
    });
    let read: Constraint = serde_json::from_value(old).unwrap();
    assert_eq!(
        read.to,
        Anchor::End {
            vector: c1,
            node: 0
        }
    );
}

#[test]
fn a_point_on_a_crossing_along_a_line_or_past_its_end_is_kept_there() {
    let mut doc = document_with(vec![
        line(p(0.0, 10.0), p(40.0, 10.0)),
        line(p(10.0, 0.0), p(10.0, 40.0)),
        line(p(60.0, 0.0), p(70.0, 9.0)),
    ]);
    let [a, b, l] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let on = |to| Constraint {
        vector: l,
        pin: Pin::Node { node: 1 },
        to,
    };
    add(
        &mut doc,
        &mut h,
        on(Anchor::Intersection {
            vector: a,
            span: 0,
            other: b,
            other_span: 0,
        }),
    );
    assert!(near(end(&doc, l), p(10.0, 10.0)));
    move_by(&mut doc, &mut h, b, p(5.0, 0.0));
    assert!(near(end(&doc, l), p(15.0, 10.0)), "followed the crossing");
    // along a line, a quarter of the way
    let mut doc2 = document_with(vec![
        line(p(0.0, 0.0), p(40.0, 0.0)),
        line(p(60.0, 60.0), p(70.0, 70.0)),
    ]);
    let [base, l2] = ids(&doc2)[..] else { panic!() };
    let mut h2 = History::default();
    let along = Constraint {
        vector: l2,
        pin: Pin::Node { node: 1 },
        to: Anchor::Along {
            vector: base,
            span: 0,
            t: 0.25,
        },
    };
    add(&mut doc2, &mut h2, along);
    assert!(near(end(&doc2, l2), p(10.0, 0.0)));
    replace(&mut doc2, &mut h2, base, line(p(0.0, 0.0), p(80.0, 0.0)));
    assert!(near(end(&doc2, l2), p(20.0, 0.0)), "still a quarter along");
    // 5 mm on past the end
    let past = Constraint {
        vector: l2,
        pin: Pin::Node { node: 0 },
        to: Anchor::Extension {
            vector: base,
            span: 0,
            at_end: true,
            past: 5.0,
        },
    };
    add(&mut doc2, &mut h2, past);
    assert!(near(nodes(&doc2.vectors[&l2])[0], p(85.0, 0.0)));
}

#[test]
fn first_come_first_stay_refuses_what_would_clash() {
    let doc = document_with(vec![
        line(p(0.0, 0.0), p(10.0, 0.0)),
        line(p(0.0, 10.0), p(10.0, 12.0)),
        Path::circle(p(50.0, 50.0), 5.0),
    ]);
    let [a, b, circle] = ids(&doc)[..] else {
        panic!()
    };
    let (pa, pb) = (doc.vectors[&a].clone(), doc.vectors[&b].clone());
    let flat = Constraint::horizontal(&pa, a, 0).unwrap();
    let mut doc = doc;
    doc.constraints = vec![flat];
    let why = |c: Constraint| can_add(&doc, &c).err().map(|e| (e.why, e.with));
    // the same rule again
    assert_eq!(why(flat), Some((ClashWhy::Already, Some(flat))));
    // its direction is set already
    let upright = Constraint::vertical(&pa, a, 0).unwrap();
    assert_eq!(why(upright), Some((ClashWhy::Direction, Some(flat))));
    let along = Constraint::parallel(&pa, a, 0, b, 0).unwrap();
    assert_eq!(why(along), Some((ClashWhy::Direction, Some(flat))));
    // level and as long as another is fine: the two together place the end
    assert_eq!(
        why(Constraint::equal_length(&pa, a, 0, b, 0).unwrap()),
        None
    );
    // a fixed end can't also be snapped elsewhere, and the level end can't be fixed
    let fixed = Constraint::fixed_point(&pa, a, 1).unwrap();
    assert_eq!(why(fixed), Some((ClashWhy::Held, Some(flat))));
    // Horizontal on a circle, Concentric on a line
    assert_eq!(
        why(Constraint {
            vector: circle,
            pin: Pin::Node { node: 1 },
            to: Anchor::Level {
                vector: circle,
                node: 0
            },
        })
        .map(|w| w.0),
        Some(ClashWhy::Unsuited)
    );
    assert_eq!(
        why(Constraint::concentric(b, 0, circle, 0)).map(|w| w.0),
        Some(ClashWhy::Unsuited)
    );
    // Parallel one way, then the other way round
    let mut doc = doc;
    let b_to_a = Constraint::parallel(&pb, b, 0, a, 0).unwrap();
    doc.constraints = vec![b_to_a];
    let a_to_b = Constraint::parallel(&pa, a, 0, b, 0).unwrap();
    let e = can_add(&doc, &a_to_b).unwrap_err();
    assert_eq!(e.why, ClashWhy::Already);
    // a tangent or square-on snap sets the direction too
    let square_on = Constraint {
        vector: b,
        pin: Pin::Node { node: 1 },
        to: Anchor::Perpendicular {
            vector: circle,
            span: 0,
        },
    };
    assert_eq!(
        can_add(&doc, &square_on).unwrap_err().why,
        ClashWhy::Direction
    );
    // a shape held whole can't have a point pulled on its own
    doc.constraints = vec![Constraint::fixed_shape(&doc.vectors[&circle], circle)];
    let pulled = Constraint {
        vector: circle,
        pin: Pin::Node { node: 0 },
        to: Anchor::End { vector: a, node: 0 },
    };
    assert_eq!(can_add(&doc, &pulled).unwrap_err().why, ClashWhy::Moves);
    assert_eq!(
        can_add(&doc, &Constraint::concentric(circle, 0, circle, 1))
            .unwrap_err()
            .why,
        ClashWhy::Held
    );
}

#[test]
fn a_clash_says_why_and_names_the_constraint_already_there() {
    let doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 0.0))]);
    let [a] = ids(&doc)[..] else { panic!() };
    let path = doc.vectors[&a].clone();
    let mut doc = doc;
    doc.constraints = vec![Constraint::horizontal(&path, a, 0).unwrap()];
    let words = can_add(&doc, &Constraint::vertical(&path, a, 0).unwrap())
        .unwrap_err()
        .words();
    assert!(
        words.contains("vertical") && words.contains("horizontal"),
        "{words}"
    );
}
