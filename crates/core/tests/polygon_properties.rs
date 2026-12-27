//! Property tests for the booleans, offsets and center lines: random shapes aimed at what
//! breaks geometry kernels (corners snapped onto a grid so edges line up and touch, points
//! doubled a hair apart, outlines that cross themselves, slivers thinner than a bit, shapes
//! sharing an edge), each result checked point by point against what it should be.
//!
//! The seed is fixed so a pull request never fails on a case nobody touched. To hunt with
//! more and other cases: `PROPTEST_CASES=5000 PROPTEST_RNG_SEED=7 cargo nextest run -p
//! powerwhittle-core --test polygon_properties`. At tens of thousands of cases the offset
//! properties still turn up issue #1071 (a union keeping a sliver under a micron wide that the
//! offset drops); anything else they find is new.

use powerwhittle_core::geometry::{Path, Point, inside, polyline_distance};
use powerwhittle_core::medial;
use powerwhittle_core::polygon::{self, Corners};
use powerwhittle_core::toolpath::cut_points;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

fn config() -> ProptestConfig {
    let env = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    ProptestConfig {
        cases: env("PROPTEST_CASES")
            .and_then(|c| u32::try_from(c).ok())
            .unwrap_or(64),
        rng_seed: RngSeed::Fixed(env("PROPTEST_RNG_SEED").unwrap_or(0x5eed)),
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

/// Points nearer an edge than this are not judged: the kernel rounds onto a fine grid and
/// curves are flattened, so which side such a point falls is not a promise.
const BAND: f64 = 0.02;
/// Round offsets are drawn with chords within the curve tolerance of the true arc.
const OFFSET_TOLERANCE: f64 = 0.05;
/// How closely the center lines look along the edges.
const SPACING: f64 = 0.5;

type Ring = Vec<Point>;
/// A boolean's name, its result, and whether a point should be in it from whether it is in
/// each shape.
type Judged = (&'static str, Vec<Path>, fn(bool, bool) -> bool);

// ----- shapes -----

/// A star: corners at random angles and distances round a center. Never crosses itself.
fn star() -> impl Strategy<Value = Ring> {
    (
        -40.0..40.0f64,
        -40.0..40.0f64,
        prop::collection::vec((0.0..1.0f64, 0.5..25.0f64), 3..14),
    )
        .prop_map(|(x, y, mut spokes)| {
            spokes.sort_by(|a, b| a.0.total_cmp(&b.0));
            spokes
                .into_iter()
                .map(|(turn, r)| {
                    let a = turn * std::f64::consts::TAU;
                    Point::new(x + r * a.cos(), y + r * a.sin())
                })
                .collect()
        })
}

/// A star with its corners snapped to a 1 mm grid: edges in line, corners on top of each
/// other, edges folding back on themselves.
fn snapped() -> impl Strategy<Value = Ring> {
    star().prop_map(|ring| ring.into_iter().map(Point::round).collect())
}

/// A star with one corner doubled a hair's breadth away.
fn nudged() -> impl Strategy<Value = Ring> {
    (
        star(),
        any::<prop::sample::Index>(),
        -9.0..-4.0f64,
        0.0..1.0f64,
    )
        .prop_map(|(mut ring, at, exponent, turn)| {
            let i = at.index(ring.len());
            let a = turn * std::f64::consts::TAU;
            let near = ring[i] + 10f64.powf(exponent) * Point::new(a.cos(), a.sin());
            ring.insert(i + 1, near);
            ring
        })
}

/// A long thin rectangle at any angle, from a thousandth of a mm to half a mm wide.
fn sliver() -> impl Strategy<Value = Ring> {
    (
        -40.0..40.0f64,
        -40.0..40.0f64,
        1.0..40.0f64,
        -3.0..-0.3f64,
        0.0..1.0f64,
    )
        .prop_map(|(x, y, length, width, turn)| {
            let a = turn * std::f64::consts::TAU;
            let along = Point::new(a.cos(), a.sin());
            let across = along.perp() * 10f64.powf(width);
            let o = Point::new(x, y);
            vec![
                o,
                o + along * length,
                o + along * length + across,
                o + across,
            ]
        })
}

/// Corners in any order: an outline that crosses itself.
fn tangled() -> impl Strategy<Value = Ring> {
    prop::collection::vec((-30.0..30.0f64, -30.0..30.0f64), 4..9)
        .prop_map(|points| points.into_iter().map(|(x, y)| Point::new(x, y)).collect())
}

fn shape() -> impl Strategy<Value = Ring> {
    prop_oneof![star(), snapped(), nudged(), sliver(), tangled()]
}

/// Shapes that never cross themselves, for the center lines.
fn plain_shape() -> impl Strategy<Value = Ring> {
    prop_oneof![star(), nudged(), sliver()]
}

/// Two squares on a 1 mm grid, often sharing part of an edge or a corner.
fn touching_squares() -> impl Strategy<Value = (Ring, Ring)> {
    (1..20i32, 1..20i32, -20..20i32, 0..2u8).prop_map(|(a, b, slide, side)| {
        let (a, b, slide) = (f64::from(a), f64::from(b), f64::from(slide));
        let square = |x: f64, y: f64, s: f64| {
            vec![
                Point::new(x, y),
                Point::new(x + s, y),
                Point::new(x + s, y + s),
                Point::new(x, y + s),
            ]
        };
        let other = if side == 0 {
            square(a, slide, b)
        } else {
            square(slide, a, b)
        };
        (square(0.0, 0.0, a), other)
    })
}

fn pair() -> impl Strategy<Value = (Ring, Ring)> {
    prop_oneof![(shape(), shape()), touching_squares()]
}

// ----- judging -----

fn path(ring: &Ring) -> Path {
    Path::polyline(ring, true)
}

fn rings(paths: &[Path]) -> Vec<Ring> {
    paths.iter().map(cut_points).collect()
}

fn closed(ring: &Ring) -> Ring {
    let mut r = ring.clone();
    r.extend(ring.first());
    r
}

fn distance_to_edges(rings: &[Ring], p: Point) -> f64 {
    rings
        .iter()
        .filter(|r| !r.is_empty())
        .map(|r| polyline_distance(&closed(r), p))
        .fold(f64::INFINITY, f64::min)
}

fn winding_number(ring: &Ring, p: Point) -> i32 {
    let mut w = 0;
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let left = (b - a).perp_dot(p - a);
        if a.y <= p.y && b.y > p.y && left > 0.0 {
            w += 1;
        } else if a.y > p.y && b.y <= p.y && left < 0.0 {
            w -= 1;
        }
    }
    w
}

/// Inside the input shapes as the booleans read them: each outline turned counterclockwise,
/// then inside wherever they wind round the point at all.
fn in_input(shapes: &[&Ring], p: Point) -> bool {
    shapes
        .iter()
        .map(|r| {
            let w = winding_number(r, p);
            if powerwhittle_core::geometry::winding(r) < 0.0 {
                -w
            } else {
                w
            }
        })
        .sum::<i32>()
        != 0
}

/// A 25 by 25 grid of points over the shapes, `margin` past them on every side.
fn samples(shapes: &[&Ring], margin: f64) -> Vec<Point> {
    let all = || shapes.iter().flat_map(|r| r.iter());
    let lo = all().fold(Point::splat(f64::INFINITY), |m, p| m.min(*p)) - margin;
    let hi = all().fold(Point::splat(f64::NEG_INFINITY), |m, p| m.max(*p)) + margin;
    let mut out = vec![];
    for i in 0..25u32 {
        for j in 0..25u32 {
            let t = Point::new(f64::from(i) / 24.0, f64::from(j) / 24.0);
            out.push(lo + (hi - lo) * t);
        }
    }
    out
}

fn assert_well_formed(what: &str, result: &[Path]) -> Result<(), TestCaseError> {
    for ring in rings(result) {
        prop_assert!(ring.len() >= 3, "{what}: a ring of {} points", ring.len());
        prop_assert!(
            ring.iter().all(|p| p.is_finite()),
            "{what}: a point that is not a number"
        );
    }
    Ok(())
}

// ----- properties -----

proptest! {
    #![proptest_config(config())]

    /// A point is in the union when it is in either shape, in the intersection when in both,
    /// in the difference when in the first and not the second.
    #[test]
    fn booleans_hold_point_by_point((a, b) in pair()) {
        let (pa, pb) = ([path(&a)], [path(&b)]);
        let cases: [Judged; 3] = [
            ("union", polygon::union(&[pa[0].clone(), pb[0].clone()]), |x, y| x || y),
            ("intersection", polygon::intersection(&pa, &pb), |x, y| x && y),
            ("difference", polygon::difference(&pa, &pb), |x, y| x && !y),
        ];
        let inputs = [a.clone(), b.clone()];
        for (what, result, rule) in cases {
            assert_well_formed(what, &result)?;
            let out = rings(&result);
            for p in samples(&[&a, &b], 1.0) {
                if distance_to_edges(&inputs, p) < BAND {
                    continue;
                }
                let want = rule(in_input(&[&a], p), in_input(&[&b], p));
                prop_assert_eq!(inside(&out, p), want, "{} at {:?}", what, p);
            }
        }
    }

    /// Round offsets: grown by d, a point is in the result exactly when it is within d of the
    /// shape (or in it); shrunk by d, exactly when it is in the shape at least d from its edge.
    /// Offsetting again and again (rings stepping in) keeps to the same.
    #[test]
    fn round_offsets_are_the_points_that_far_from_the_edge(
        ring in shape(),
        distance in 0.05..6.0f64,
        grow in any::<bool>(),
    ) {
        let d = if grow { distance } else { -distance };
        let shape = [path(&ring)];
        let region = rings(&polygon::union(&shape));
        for (what, result) in [
            ("offset", polygon::offset(&shape, d, Corners::Round)),
            ("offset_again", polygon::offset_again(&shape, d)),
        ] {
            assert_well_formed(what, &result)?;
            let out = rings(&result);
            for p in samples(&[&ring], distance + 1.0) {
                let edge = distance_to_edges(&region, p);
                let signed = if inside(&region, p) { -edge } else { edge };
                if (signed - d).abs() < OFFSET_TOLERANCE || edge < BAND {
                    continue;
                }
                prop_assert_eq!(inside(&out, p), signed < d, "{} {} at {:?}", what, d, p);
            }
        }
    }

    /// Sharp offsets reach at least as far as round ones when growing (the mitred corners
    /// stick out past the arcs) and no further when shrinking.
    #[test]
    fn sharp_offsets_bound_the_round_ones(
        ring in shape(),
        distance in 0.05..6.0f64,
        grow in any::<bool>(),
    ) {
        let d = if grow { distance } else { -distance };
        let shape = [path(&ring)];
        let region = rings(&polygon::union(&shape));
        let result = polygon::offset(&shape, d, Corners::Sharp);
        assert_well_formed("sharp offset", &result)?;
        let out = rings(&result);
        for p in samples(&[&ring], distance + 1.0) {
            let edge = distance_to_edges(&region, p);
            if edge < BAND {
                continue;
            }
            let signed = if inside(&region, p) { -edge } else { edge };
            if grow && signed < d - OFFSET_TOLERANCE {
                prop_assert!(inside(&out, p), "{} at {:?} left out", d, p);
            }
            if !grow && inside(&out, p) {
                prop_assert!(signed < d + OFFSET_TOLERANCE, "{} at {:?} let in", d, p);
            }
        }
    }

    /// Every center line point is inside the shape, and its distance is never more than the
    /// true distance to the nearest edge, so a V-bit sized by it never cuts past an edge. Where
    /// a thin spike ends, the line may run on past the edge by up to the spacing it was looked
    /// at with, but only at no depth, where the bit does not cut.
    #[test]
    fn centre_lines_stay_inside_and_never_overreach(ring in plain_shape()) {
        let regions = polygon::regions(&[path(&ring)]);
        let edges = rings(&regions);
        for line in medial::centre_lines(&regions, SPACING) {
            prop_assert_eq!(line.points.len(), line.radii.len());
            for (&p, &r) in line.points.iter().zip(&line.radii) {
                prop_assert!(p.is_finite() && r.is_finite() && r >= 0.0, "{:?} {}", p, r);
                let edge = distance_to_edges(&edges, p);
                prop_assert!(
                    inside(&edges, p) || (edge < SPACING && r == 0.0),
                    "{:?} is {} outside, {} deep", p, edge, r
                );
                prop_assert!(r <= edge + 1e-6, "{:?}: radius {} but the edge is {} away", p, r, edge);
            }
        }
    }
}
