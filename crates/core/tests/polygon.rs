use powerwhittle_core::Change;
use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point, Segment};
use powerwhittle_core::polygon::{self, Corners};
use powerwhittle_core::testing::square;
use std::f64::consts::PI;

fn total_area(paths: &[Path]) -> f64 {
    paths.iter().map(polygon::area).sum()
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

#[test]
fn area_of_a_square_and_a_circle() {
    assert!(close(polygon::area(&square(0.0, 0.0, 10.0)), 100.0, 1e-9));
    // flattening to TOLERANCE can lose at most perimeter x tolerance
    let bound = 2.0 * PI * 10.0 * polygon::TOLERANCE;
    assert!(close(
        polygon::area(&Path::circle(Point::ZERO, 10.0)),
        PI * 100.0,
        bound
    ));
}

#[test]
fn union_of_overlapping_squares_is_one_outline() {
    let out = polygon::union(&[square(0.0, 0.0, 10.0), square(5.0, 5.0, 10.0)]);
    assert_eq!(out.len(), 1);
    assert!(close(total_area(&out), 175.0, 1e-6));
}

#[test]
fn union_of_separate_squares_keeps_both() {
    assert_eq!(
        polygon::union(&[square(0.0, 0.0, 10.0), square(20.0, 0.0, 10.0)]).len(),
        2
    );
}

#[test]
fn difference_and_intersection() {
    let (a, b) = (square(0.0, 0.0, 10.0), square(5.0, 5.0, 10.0));
    assert!(close(
        total_area(&polygon::difference(
            std::slice::from_ref(&a),
            std::slice::from_ref(&b)
        )),
        75.0,
        1e-6
    ));
    assert!(close(
        total_area(&polygon::intersection(&[a], &[b])),
        25.0,
        1e-6
    ));
}

#[test]
fn a_hole_comes_back_as_its_own_closed_path() {
    let out = polygon::difference(&[square(0.0, 0.0, 10.0)], &[square(3.0, 3.0, 4.0)]);
    assert_eq!(out.len(), 2, "outline plus hole");
    assert!(out.iter().all(|p| p.closed));
}

#[test]
fn offsetting_outwards_with_round_and_sharp_corners() {
    let s = [square(0.0, 0.0, 10.0)];
    assert!(close(
        total_area(&polygon::offset(&s, 1.0, Corners::Sharp)),
        144.0,
        1e-3
    ));
    assert!(close(
        total_area(&polygon::offset(&s, 1.0, Corners::Round)),
        140.0 + PI,
        0.05
    ));
}

#[test]
fn offsetting_inwards_shrinks() {
    assert!(close(
        total_area(&polygon::offset(
            &[square(0.0, 0.0, 10.0)],
            -1.0,
            Corners::Sharp
        )),
        64.0,
        1e-3
    ));
}

#[test]
fn reversing_a_path_walks_it_backwards_exactly() {
    let path = Path {
        start: Point::new(0.0, 0.0),
        segments: vec![
            Segment::Line {
                to: Point::new(10.0, 0.0),
            },
            Segment::Arc {
                to: Point::new(10.0, 10.0),
                center: Point::new(10.0, 5.0),
                ccw: true,
            },
            Segment::Cubic {
                c1: Point::new(5.0, 15.0),
                c2: Point::new(2.0, 12.0),
                to: Point::new(0.0, 10.0),
            },
        ],
        closed: false,
    };
    let back = path.reversed();
    assert_eq!(back.start, Point::new(0.0, 10.0));
    assert_eq!(
        back.segments[0],
        Segment::Cubic {
            c1: Point::new(2.0, 12.0),
            c2: Point::new(5.0, 15.0),
            to: Point::new(10.0, 10.0)
        }
    );
    assert_eq!(
        back.segments[1],
        Segment::Arc {
            to: Point::new(10.0, 0.0),
            center: Point::new(10.0, 5.0),
            ccw: false
        }
    );
    assert_eq!(
        back.segments[2],
        Segment::Line {
            to: Point::new(0.0, 0.0)
        }
    );
    assert_eq!(back.reversed(), path);
}

#[test]
fn swap_replaces_vectors_with_new_selected_ones() {
    let mut doc = Document::default();
    let setup = Change::add_and_select(&doc, square(0.0, 0.0, 1.0));
    doc.apply(&setup).unwrap();
    let change = Change::swap(
        &doc,
        [EntityId(1)],
        vec![square(5.0, 5.0, 1.0), square(9.0, 9.0, 1.0)],
    );
    doc.apply(&change).unwrap();
    assert!(!doc.vectors.contains_key(&EntityId(1)));
    assert_eq!(doc.vectors.len(), 2);
    assert_eq!(doc.selection.len(), 2);
}

#[test]
fn regions_make_inner_paths_holes_and_shrinking_grows_the_holes() {
    use powerwhittle_core::geometry::inside;
    let regions = polygon::regions(&[square(0.0, 0.0, 100.0), square(40.0, 40.0, 20.0)]);
    assert_eq!(regions.len(), 2, "outline and hole");
    let shrunk = polygon::offset_regions(&regions, -5.0, Corners::Sharp);
    let mut areas: Vec<f64> = shrunk.iter().map(polygon::area).collect();
    areas.sort_by(f64::total_cmp);
    assert!(
        close(areas[0], 900.0, 1e-3) && close(areas[1], 8100.0, 1e-3),
        "{areas:?}"
    );
    let rings: Vec<Vec<Point>> = shrunk.iter().map(|p| p.flatten(0.01)).collect();
    assert!(inside(&rings, Point::new(20.0, 50.0)));
    assert!(
        !inside(&rings, Point::new(37.0, 50.0)),
        "the hole grew to 35"
    );
    assert!(
        !inside(&rings, Point::new(3.0, 50.0)),
        "the outline shrank to 5"
    );
}

#[test]
fn mitred_corners_go_out_to_a_point_no_further_than_the_reach() {
    let p = Point::new;
    // an 11.3° tip at the origin, whose full mitre 1 mm out reaches about 10 mm from it
    let thin = polygon::regions(&[Path::polyline(
        &[p(0.0, 0.0), p(50.0, 0.0), p(50.0, 10.0)],
        true,
    )]);
    let furthest = |reach: f64| {
        polygon::offset_regions_mitred(&thin, 1.0, reach)
            .iter()
            .flat_map(|ring| ring.flatten(0.01))
            .filter(|q| q.x < 0.0)
            .map(Point::length)
            .fold(0.0, f64::max)
    };
    assert!(close(
        furthest(20.0),
        1.0 / (0.2f64.atan() / 2.0).sin(),
        0.01
    ));
    assert!(furthest(2.0) <= 2.0 + 1e-3, "{}", furthest(2.0));
    // a square's corners are well inside the reach: mitred all the way
    let squared =
        polygon::offset_regions_mitred(&polygon::regions(&[square(0.0, 0.0, 10.0)]), 1.0, 2.0);
    assert!(close(total_area(&squared), 144.0, 1e-3));
}

#[test]
fn stepping_regions_again_and_again_keeps_the_rings_light_and_true() {
    // a hole's rounded corners came back with twice the points every step (each point of
    // the last ring got its own little round corner), so 30 steps took minutes
    let regions = polygon::regions(&[square(0.0, 0.0, 40.0), square(15.0, 15.0, 10.0)]);
    let mut rings = regions.clone();
    for _ in 0..20 {
        rings = polygon::offset_regions_again(&rings, -0.25);
    }
    let points: usize = rings.iter().map(|r| r.segments.len()).sum();
    assert!(points < 400, "{points} points");
    // the same as shrinking by the whole 5 mm at once
    let once = polygon::offset_regions(&regions, -5.0, Corners::Round);
    let mut areas: Vec<f64> = rings.iter().map(polygon::area).collect();
    let mut expected: Vec<f64> = once.iter().map(polygon::area).collect();
    areas.sort_by(f64::total_cmp);
    expected.sort_by(f64::total_cmp);
    assert_eq!(areas.len(), expected.len());
    for (a, e) in areas.iter().zip(&expected) {
        assert!(close(*a, *e, 0.5), "{areas:?} vs {expected:?}");
    }
}

#[test]
fn offsetting_again_and_again_keeps_an_inside_corner_light() {
    // an L's inside corner rounds off more each step in; it doubled its points each time
    let p = Point::new;
    let l = Path::polyline(
        &[
            p(0.0, 0.0),
            p(100.0, 0.0),
            p(100.0, 40.0),
            p(40.0, 40.0),
            p(40.0, 100.0),
            p(0.0, 100.0),
        ],
        true,
    );
    let mut rings = vec![l.clone()];
    for _ in 0..30 {
        rings = polygon::offset_again(&rings, -0.5);
    }
    let points: usize = rings.iter().map(|r| r.segments.len()).sum();
    assert!(points < 400, "{points} points");
    let once = polygon::offset(&[l], -15.0, Corners::Round);
    assert!(close(total_area(&rings), total_area(&once), 0.5));
}

#[test]
fn pieces_keep_each_outline_with_its_holes() {
    // a frame (a square with a square hole), an island in the hole, and a square apart
    let regions = polygon::regions(&[
        square(0.0, 0.0, 30.0),
        square(5.0, 5.0, 20.0),
        square(10.0, 10.0, 10.0),
        square(50.0, 0.0, 10.0),
    ]);
    let mut pieces = polygon::pieces(&regions);
    pieces.sort_by(|a, b| total_area(a).total_cmp(&total_area(b)));
    let shapes: Vec<(usize, f64)> = pieces
        .iter()
        .map(|p| (p.len(), p.iter().map(polygon::area).fold(0.0, f64::max)))
        .collect();
    assert_eq!(shapes, vec![(1, 100.0), (1, 100.0), (2, 900.0)]);
}

/// A figure eight: two 10 mm triangles meeting at (5, 5), the left loop running one way
/// round and the right loop the other.
fn figure_eight() -> Path {
    let p = Point::new;
    Path::polyline(
        &[p(0.0, 0.0), p(10.0, 10.0), p(10.0, 0.0), p(0.0, 10.0)],
        true,
    )
}

fn inside_of(paths: &[Path], at: Point) -> bool {
    let rings: Vec<Vec<Point>> = paths
        .iter()
        .map(|p| p.flatten(polygon::TOLERANCE))
        .collect();
    powerwhittle_core::geometry::inside(&rings, at)
}

#[test]
fn an_outline_that_crosses_itself_offsets_both_its_loops() {
    // issue #1070: the loop running backwards was offset as a hole
    let (left, right) = (Point::new(2.0, 5.0), Point::new(8.0, 5.0));
    let shrunk = polygon::offset(&[figure_eight()], -0.5, Corners::Round);
    assert!(
        inside_of(&shrunk, left) && inside_of(&shrunk, right),
        "shrunk"
    );
    let grown = polygon::offset(&[figure_eight()], 0.5, Corners::Sharp);
    let beside = [Point::new(-0.3, 5.0), Point::new(10.3, 5.0)];
    assert!(beside.iter().all(|&at| inside_of(&grown, at)), "grown");
}

#[test]
fn a_shape_over_the_backwards_loop_of_a_figure_eight_adds_to_it() {
    // issue #1070: the backwards loop counted as minus one and cancelled the overlap
    let over_right = square(6.0, 3.0, 8.0);
    let joined = polygon::union(&[figure_eight(), over_right]);
    for at in [
        Point::new(2.0, 5.0),
        Point::new(8.0, 5.0),
        Point::new(13.0, 5.0),
    ] {
        assert!(inside_of(&joined, at), "{at:?} left out");
    }
    assert!(
        close(total_area(&joined), 25.0 + 25.0 + 64.0 - 19.5, 1e-6),
        "{}",
        total_area(&joined)
    );
}

/// The nearest any point of `out` comes to the closed outline through `ring`.
fn nearest_to(ring: &[Point], out: &[Path]) -> f64 {
    let mut edge = ring.to_vec();
    edge.extend(ring.first());
    out.iter()
        .flat_map(|p| p.flatten(polygon::TOLERANCE))
        .map(|p| powerwhittle_core::geometry::polyline_distance(&edge, p))
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn a_sharp_offset_keeps_its_distance_where_two_points_sit_a_hair_apart() {
    // issue #1069: a doubled node 6 microns apart (as imported drawings often have) made the
    // corner turn almost all the way back, and the sharp offset came 2.7 mm from the edge
    let p = Point::new;
    let ring = [
        p(0.5, 0.0),
        p(-13.311_672, 19.400_582),
        p(-22.325_758, -1.374_138),
        p(-9.177_022_671, -4.488_056_295),
        p(-9.177_028_359, -4.488_055_055),
        p(-20.744_926, -13.589_762),
        p(-0.566_565, -2.664_453),
        p(0.488_584, -0.106_236),
    ];
    for corners in [Corners::Sharp, Corners::Round] {
        let out = polygon::offset(&[Path::polyline(&ring, true)], -4.5, corners);
        assert!(!out.is_empty(), "{corners:?}");
        let nearest = nearest_to(&ring, &out);
        assert!(
            nearest > 4.5 - 0.01,
            "{corners:?}: {nearest} mm from the edge"
        );
    }
}

/// #1071: where an outline crosses itself close to one of its own corners, union could
/// hand back an extra ring of no area, a spike thinner than a micron, which offset leaves
/// out. Nobody can cut a micron, so union leaves it out too and the two agree.
#[test]
fn union_leaves_out_a_ring_of_no_area_where_an_outline_crosses_itself() {
    let star = Path::polyline(
        &[
            Point::new(-29.659, 0.0),
            Point::new(-11.025, 26.137),
            Point::new(28.603, 10.860),
            Point::new(-16.603, 25.686),
            Point::new(13.592, 15.780),
        ],
        true,
    );
    let rings = polygon::union(std::slice::from_ref(&star));
    for ring in &rings {
        let area = polygon::area(ring).abs();
        let mut at = ring.start;
        let length: f64 = ring
            .segments
            .iter()
            .map(|s| {
                let to = s.end();
                let d = at.distance(to);
                at = to;
                d
            })
            .sum();
        assert!(
            2.0 * area / length >= 1e-3,
            "a ring {:.2e} mm wide (area {area:.2e}): {:?} {ring:?}",
            2.0 * area / length,
            rings.iter().map(polygon::area).collect::<Vec<_>>()
        );
    }
}
