//! Rules put on by hand: which fit what is picked, which would clash, and Horizontal and
//! Vertical holding the start end when the far end is already held.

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
    let mut kept = doc.constraints.clone();
    kept.push(c);
    let mut b = Change::builder(doc);
    b.set_constraints(kept);
    h.apply(doc, b.finish()).unwrap();
}

fn one(vector: EntityId) -> Picked {
    Picked {
        vector,
        near: None,
        node: None,
    }
}

/// The kinds offered as fitting (clashing or not), in menu order.
fn fitting(offers: &[Offer]) -> Vec<SnapKind> {
    offers
        .iter()
        .filter(|o| !matches!(o.made, Err(Refused::Unfit)))
        .map(|o| o.kind)
        .collect()
}

fn made(offers: &[Offer], kind: SnapKind) -> Constraint {
    let offer = offers.iter().find(|o| o.kind == kind).unwrap();
    match &offer.made {
        Ok(c) => *c,
        Err(e) => panic!("{kind:?} refused: {e:?}"),
    }
}

#[test]
fn every_rule_is_offered_in_order_and_only_those_that_fit_are_not_unfit() {
    let doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 3.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let offers = offers(&doc, &[one(l)]);
    let kinds: Vec<SnapKind> = offers.iter().map(|o| o.kind).collect();
    assert_eq!(kinds, HAND_KINDS);
    assert_eq!(
        fitting(&offers),
        [SnapKind::Horizontal, SnapKind::Vertical, SnapKind::Fixed]
    );
}

#[test]
fn two_lines_fit_parallel_and_equal_and_two_circles_fit_equal_and_concentric() {
    let doc = document_with(vec![
        line(p(0.0, 0.0), p(10.0, 0.0)),
        line(p(0.0, 5.0), p(4.0, 9.0)),
        Path::circle(p(40.0, 0.0), 10.0),
        Path::circle(p(80.0, 0.0), 5.0),
    ]);
    let [a, b, c, d] = ids(&doc)[..] else {
        panic!()
    };
    let lines = offers(&doc, &[one(a), one(b)]);
    assert_eq!(fitting(&lines), [SnapKind::Parallel, SnapKind::Equal]);
    let circles = offers(&doc, &[one(c), one(d)]);
    assert_eq!(fitting(&circles), [SnapKind::Equal, SnapKind::Concentric]);
    // a line and a circle share no rule
    assert_eq!(fitting(&offers(&doc, &[one(a), one(c)])), []);
    // the first is the one that stays still: the second is the one that moves
    let concentric = made(&circles, SnapKind::Concentric);
    assert_eq!(concentric.vector, d);
    assert!(concentric.to.vectors().any(|v| v == c));
}

#[test]
fn a_shape_of_many_spans_uses_the_span_nearest_where_it_was_picked() {
    let doc = document_with(vec![Path::polyline(
        &[p(0.0, 0.0), p(10.0, 1.0), p(11.0, 10.0)],
        false,
    )]);
    let [s] = ids(&doc)[..] else { panic!() };
    // no place: which side is meant can't be told, so only Fixed fits
    assert_eq!(fitting(&offers(&doc, &[one(s)])), [SnapKind::Fixed]);
    let picked = Picked {
        near: Some(p(10.6, 6.0)),
        ..one(s)
    };
    let offers = offers(&doc, &[picked]);
    let mut doc = doc;
    let mut h = History::default();
    add(&mut doc, &mut h, made(&offers, SnapKind::Vertical));
    let at = nodes(&doc.vectors[&s]);
    assert!(
        (at[2].x - 10.0).abs() < 1e-6,
        "second side made upright: {at:?}"
    );
    assert!(at[1].distance(p(10.0, 1.0)) < 1e-6, "first side left alone");
}

#[test]
fn fixed_holds_a_picked_node_or_else_the_whole_shape() {
    let doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 3.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let whole = made(&offers(&doc, &[one(l)]), SnapKind::Fixed);
    assert!(matches!(whole.pin, Pin::Whole { .. }));
    let node = Picked {
        node: Some(1),
        ..one(l)
    };
    let point = made(&offers(&doc, &[node]), SnapKind::Fixed);
    assert_eq!(point.pin, Pin::Node { node: 1 });
}

#[test]
fn a_rule_that_would_clash_is_offered_with_its_reason_and_not_made() {
    let mut doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 3.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let level = made(&offers(&doc, &[one(l)]), SnapKind::Horizontal);
    add(&mut doc, &mut h, level);
    let offers = offers(&doc, &[one(l)]);
    let vertical = offers
        .iter()
        .find(|o| o.kind == SnapKind::Vertical)
        .unwrap();
    let Err(Refused::Clash(clash)) = &vertical.made else {
        panic!("{:?}", vertical.made)
    };
    assert_eq!(clash.why, ClashWhy::Direction);
    assert!(clash.words().contains("horizontal"), "{}", clash.words());
}

#[test]
fn horizontal_holds_the_start_end_when_the_far_end_is_already_held() {
    let mut doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 3.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    let far = Constraint::fixed_point(&doc.vectors[&l], l, 1).unwrap();
    add(&mut doc, &mut h, far);
    let level = made(&offers(&doc, &[one(l)]), SnapKind::Horizontal);
    assert_eq!(level.pin, Pin::Node { node: 0 }, "the start end moves");
    add(&mut doc, &mut h, level);
    let at = nodes(&doc.vectors[&l]);
    assert!(at[0].distance(p(0.0, 3.0)) < 1e-6, "{at:?}");
    assert!(at[1].distance(p(10.0, 3.0)) < 1e-6, "the held end stayed");
    // its mark is along the line, and a second direction still clashes
    let mark = doc.constraint_marks()[1].1;
    assert!(mark.distance(p(5.0, 3.0)) < 1e-6, "{mark:?}");
    let o = offers(&doc, &[one(l)]);
    let vertical = o.iter().find(|o| o.kind == SnapKind::Vertical).unwrap();
    assert!(matches!(&vertical.made, Err(Refused::Clash(c)) if c.why == ClashWhy::Direction));
}

#[test]
fn horizontal_with_both_ends_held_clashes() {
    let mut doc = document_with(vec![line(p(0.0, 0.0), p(10.0, 3.0))]);
    let [l] = ids(&doc)[..] else { panic!() };
    let mut h = History::default();
    for node in [0, 1] {
        let c = Constraint::fixed_point(&doc.vectors[&l], l, node).unwrap();
        add(&mut doc, &mut h, c);
    }
    let o = offers(&doc, &[one(l)]);
    let level = o.iter().find(|o| o.kind == SnapKind::Horizontal).unwrap();
    assert!(
        matches!(&level.made, Err(Refused::Clash(c)) if c.why == ClashWhy::Held),
        "{:?}",
        level.made
    );
}
