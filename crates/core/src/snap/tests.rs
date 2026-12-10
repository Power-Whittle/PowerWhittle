use super::*;
use crate::testing::{document_with, square};

#[test]
fn rotate_snap_angles_default_to_the_standard_steps_and_load_when_missing() {
    let s = SnapOptions::default();
    assert_eq!(s.steps(), crate::handles::Steps::STANDARD);
    // options saved before the angles existed still load, with the standard ones
    let mut old = serde_json::to_value(&s).expect("serialises");
    let map = old.as_object_mut().expect("an object");
    map.remove("rotate_step");
    map.remove("fine_rotate_step");
    let loaded: SnapOptions = serde_json::from_value(old).expect("loads");
    assert_eq!(loaded, s);
}

#[test]
fn rotate_snap_angles_halve_a_turn_to_22_5_then_go_every_10_or_5() {
    let angles: Vec<f64> = RotateSnap::ALL.iter().map(|r| r.degrees()).collect();
    assert_eq!(angles, [90.0, 45.0, 22.5, 10.0, 5.0]);
    assert_eq!(
        SnapOptions::default().rotate_step.degrees(),
        22.5,
        "the default"
    );
    // the dialog offers just these, labelled in degrees
    let schema = serde_json::to_value(schemars::schema_for!(SnapOptions)).expect("schema");
    let text = schema.to_string();
    for label in ["90°", "45°", "22.5°", "10°", "5°"] {
        assert!(text.contains(&format!("\"title\":\"{label}\"")), "{label}");
    }
    // kept by its angle
    let s = SnapOptions {
        rotate_step: RotateSnap::Ten,
        ..SnapOptions::default()
    };
    let json = serde_json::to_value(&s).expect("serialises");
    assert_eq!(json["rotate_step"], "10");
    let back: SnapOptions = serde_json::from_value(json).expect("loads");
    assert_eq!(back.rotate_step, RotateSnap::Ten);
}

#[test]
fn a_line_end_snaps_square_onto_a_span_and_onto_a_tangent() {
    let doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        crate::geometry::Path::circle(Point::new(50.0, 70.0), 10.0),
    ]);
    let s = SnapOptions::default();
    let (from, at) = (Point::new(50.0, 14.0), Point::new(30.4, 14.5));
    assert_eq!(
        s.snap_from(&doc, from, at, 1.0),
        Point::new(30.0, 14.0),
        "square onto the right side"
    );
    assert_eq!(s.snap(&doc, at, 1.0), Point::new(30.0, 14.5), "no start");
    let tangent = Point::new(55.0, 70.0 - 75.0_f64.sqrt());
    let got = s.snap_from(&doc, Point::new(70.0, 70.0), Point::new(55.3, 61.6), 1.0);
    assert!(got.distance(tangent) < 1e-9, "{got:?}");
    let off = SnapOptions {
        smart_snapping: false,
        tangent: false,
        perpendicular: false,
        ..SnapOptions::default()
    };
    assert_eq!(off.snap_from(&doc, from, at, 1.0), at);
}

#[test]
fn each_snap_says_what_it_is() {
    let doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        crate::geometry::Path::circle(Point::new(50.0, 70.0), 10.0),
    ]);
    let s = SnapOptions::default();
    let kind = |from, at| s.find(&doc, from, at, 1.0).map(|k| k.kind);
    assert_eq!(kind(None, Point::new(29.6, 30.3)), Some(SnapKind::End));
    assert_eq!(kind(None, Point::new(20.4, 10.2)), Some(SnapKind::Mid));
    assert_eq!(
        kind(None, Point::new(50.2, 70.2)),
        Some(SnapKind::ArcCenter)
    );
    assert_eq!(
        kind(None, Point::new(19.5, 20.5)),
        Some(SnapKind::ObjectCenter)
    );
    assert_eq!(kind(None, Point::new(0.3, 0.2)), Some(SnapKind::JobPoint));
    assert_eq!(kind(None, Point::new(29.7, 45.0)), Some(SnapKind::Aligned));
    assert_eq!(kind(None, Point::new(57.0, 57.0)), None, "nothing near");
    let from = Point::new(50.0, 14.0);
    assert_eq!(
        kind(Some(from), Point::new(30.4, 14.5)),
        Some(SnapKind::Perpendicular)
    );
    assert_eq!(
        kind(Some(Point::new(70.0, 70.0)), Point::new(55.3, 61.6)),
        Some(SnapKind::Tangent)
    );
    for k in [SnapKind::End, SnapKind::Mid, SnapKind::Tangent] {
        assert!(!k.label().is_empty() && !k.explain().is_empty());
    }
}

#[test]
fn tangent_snapping_works_with_smart_snapping_off() {
    let doc = document_with(vec![crate::geometry::Path::circle(
        Point::new(50.0, 70.0),
        10.0,
    )]);
    let s = SnapOptions {
        smart_snapping: false,
        ..SnapOptions::default()
    };
    let tangent = Point::new(55.0, 70.0 - 75.0_f64.sqrt());
    let got = s.snap_from(&doc, Point::new(70.0, 70.0), Point::new(55.3, 61.6), 1.0);
    assert!(got.distance(tangent) < 1e-9, "{got:?}");
    let off = SnapOptions {
        tangent: false,
        perpendicular: false,
        ..s
    };
    assert_eq!(
        off.snap_from(&doc, Point::new(70.0, 70.0), Point::new(55.3, 61.6), 1.0),
        Point::new(55.3, 61.6)
    );
}

#[test]
fn a_line_snaps_tangent_and_square_onto_a_bezier_curve() {
    use crate::geometry::Path;
    // a hump from (0, 0) up to its top at (20, 15) and down to (40, 0)
    let hump = Path {
        start: Point::new(0.0, 0.0),
        segments: vec![Segment::Cubic {
            c1: Point::new(0.0, 20.0),
            c2: Point::new(40.0, 20.0),
            to: Point::new(40.0, 0.0),
        }],
        closed: false,
    };
    let doc = document_with(vec![hump]);
    // the top is the curve's middle too: leave that and the centre out
    let s = SnapOptions {
        job_center_and_corners: false,
        smart_snapping: false,
        span_mid_points: false,
        object_centers: false,
        ..SnapOptions::default()
    };
    // from straight above the top, the line meets it square on at the top
    let hit = s.find(
        &doc,
        Some(Point::new(20.0, 40.0)),
        Point::new(20.4, 15.3),
        1.0,
    );
    let hit = hit.expect("square on");
    assert_eq!(hit.kind, SnapKind::Perpendicular);
    assert!(hit.at.distance(Point::new(20.0, 15.0)) < 1e-6, "{hit:?}");
    // from level with the top, far to the right, the line just touches it at the top
    let hit = s.find(
        &doc,
        Some(Point::new(100.0, 15.0)),
        Point::new(19.6, 14.8),
        1.0,
    );
    let hit = hit.expect("touching");
    assert_eq!(hit.kind, SnapKind::Tangent);
    assert!(hit.at.distance(Point::new(20.0, 15.0)) < 1e-6, "{hit:?}");
}

#[test]
fn points_snap_to_corners_middles_centres_and_the_grid() {
    let doc = document_with(vec![square(10.0, 10.0, 20.0)]);
    let s = SnapOptions::default();
    assert_eq!(
        s.snap(&doc, Point::new(29.6, 30.3), 1.0),
        Point::new(30.0, 30.0),
        "a corner"
    );
    assert_eq!(
        s.snap(&doc, Point::new(20.4, 10.2), 1.0),
        Point::new(20.0, 10.0),
        "a middle"
    );
    assert_eq!(
        s.snap(&doc, Point::new(19.5, 20.5), 1.0),
        Point::new(20.0, 20.0),
        "the centre"
    );
    assert_eq!(
        s.snap(&doc, Point::new(57.0, 57.0), 1.0),
        Point::new(57.0, 57.0),
        "nothing near"
    );
    let grid = SnapOptions {
        snap_to_grid: true,
        ..SnapOptions::default()
    };
    assert_eq!(
        grid.snap(&doc, Point::new(57.0, 53.0), 1.0),
        Point::new(60.0, 50.0)
    );
    let none = SnapOptions {
        geometry_snapping: false,
        job_center_and_corners: false,
        ..SnapOptions::default()
    };
    assert_eq!(
        none.snap(&doc, Point::new(29.6, 30.3), 1.0),
        Point::new(29.6, 30.3)
    );
}

#[test]
fn smart_snapping_runs_on_along_a_span_and_square_to_it() {
    let doc = document_with(vec![crate::geometry::Path::polyline(
        &[Point::new(0.0, 0.0), Point::new(10.0, 10.0)],
        false,
    )]);
    let s = SnapOptions {
        job_center_and_corners: false,
        ..SnapOptions::default()
    };
    let on = s.snap(&doc, Point::new(20.3, 19.8), 1.0);
    assert!(
        on.distance(Point::new(20.05, 20.05)) < 1e-9,
        "on along it: {on}"
    );
    let square = s.snap(&doc, Point::new(16.1, 3.8), 1.0);
    assert!(
        square.distance(Point::new(16.15, 3.85)) < 1e-9,
        "square to it: {square}"
    );
    let off = SnapOptions {
        smart_snapping: false,
        extension: false,
        ..s
    };
    assert_eq!(
        off.snap(&doc, Point::new(20.3, 19.8), 1.0),
        Point::new(20.3, 19.8)
    );
}

#[test]
fn smart_snapping_lines_the_pointer_up_with_a_point() {
    let doc = document_with(vec![square(10.0, 10.0, 20.0)]);
    let s = SnapOptions::default();
    assert_eq!(
        s.snap(&doc, Point::new(29.7, 45.0), 1.0),
        Point::new(30.0, 45.0),
        "straight above the right side"
    );
    assert_eq!(
        s.snap(&doc, Point::new(45.0, 19.4), 1.0),
        Point::new(45.0, 20.0),
        "level with the centre"
    );
    // the right side runs on up to there too: its own tick
    let off = SnapOptions {
        smart_snapping: false,
        extension: false,
        ..SnapOptions::default()
    };
    assert_eq!(
        off.snap(&doc, Point::new(29.7, 45.0), 1.0),
        Point::new(29.7, 45.0)
    );
}

#[test]
fn guides_pull_the_pointer_onto_them() {
    use crate::document::Guide;
    let mut doc = document_with(vec![]);
    doc.guides = vec![Guide::vertical(42.0), Guide::horizontal(17.0)];
    let s = SnapOptions {
        job_center_and_corners: false,
        ..SnapOptions::default()
    };
    assert_eq!(
        s.snap(&doc, Point::new(42.6, 70.0), 1.0),
        Point::new(42.0, 70.0)
    );
    assert_eq!(
        s.snap(&doc, Point::new(41.5, 16.5), 1.0),
        Point::new(42.0, 17.0),
        "where they cross"
    );
    let off = SnapOptions {
        geometry_snapping: false,
        ..s
    };
    assert_eq!(
        off.snap(&doc, Point::new(42.6, 70.0), 1.0),
        Point::new(42.6, 70.0)
    );
}

#[test]
fn an_arc_snaps_to_its_middle_and_centre() {
    let doc = document_with(vec![crate::geometry::Path::circle(
        Point::new(50.0, 50.0),
        10.0,
    )]);
    let s = SnapOptions::default();
    assert!(
        s.snap(&doc, Point::new(50.3, 59.8), 1.0)
            .distance(Point::new(50.0, 60.0))
            < 1e-9
    );
    assert_eq!(
        s.snap(&doc, Point::new(50.2, 50.2), 1.0),
        Point::new(50.0, 50.0)
    );
}

#[test]
fn options_saved_before_the_new_snaps_load_with_their_defaults() {
    let s = SnapOptions::default();
    assert!(s.auto_constrain, "Auto Constrain starts on");
    assert!(s.quadrants && s.intersections && s.extension && s.tangent && s.perpendicular);
    assert!(!s.nearest, "Nearest starts off");
    let mut old = serde_json::to_value(&s).expect("serialises");
    let map = old.as_object_mut().expect("an object");
    for key in [
        "auto_constrain",
        "quadrants",
        "intersections",
        "nearest",
        "extension",
        "tangent",
        "perpendicular",
    ] {
        map.remove(key);
    }
    map.insert("tangent_and_perpendicular".into(), true.into());
    SnapOptions::upgrade(&mut old);
    let loaded: SnapOptions = serde_json::from_value(old).expect("loads");
    assert_eq!(loaded, s);
}

#[test]
fn an_old_tangent_and_perpendicular_tick_left_off_turns_both_off() {
    let mut old = serde_json::to_value(SnapOptions::default()).expect("serialises");
    let map = old.as_object_mut().expect("an object");
    map.remove("tangent");
    map.remove("perpendicular");
    map.insert("tangent_and_perpendicular".into(), false.into());
    SnapOptions::upgrade(&mut old);
    assert!(
        old.get("tangent_and_perpendicular").is_none(),
        "the old key goes"
    );
    let loaded: SnapOptions = serde_json::from_value(old).expect("loads");
    assert!(!loaded.tangent && !loaded.perpendicular);
    // a file already split keeps its own ticks
    let mut new = serde_json::to_value(SnapOptions {
        tangent: false,
        ..SnapOptions::default()
    })
    .expect("serialises");
    SnapOptions::upgrade(&mut new);
    let loaded: SnapOptions = serde_json::from_value(new).expect("loads");
    assert!(!loaded.tangent && loaded.perpendicular);
}

#[test]
fn tangent_and_perpendicular_have_their_own_ticks() {
    let doc = document_with(vec![
        square(10.0, 10.0, 20.0),
        crate::geometry::Path::circle(Point::new(50.0, 70.0), 10.0),
    ]);
    let plain = SnapOptions {
        smart_snapping: false,
        extension: false,
        ..SnapOptions::default()
    };
    let kind = |s: &SnapOptions, from, at| s.find(&doc, Some(from), at, 1.0).map(|k| k.kind);
    let (square_from, square_at) = (Point::new(50.0, 14.0), Point::new(30.4, 14.5));
    let (touch_from, touch_at) = (Point::new(70.0, 70.0), Point::new(55.3, 61.6));
    let no_tangent = SnapOptions {
        tangent: false,
        ..plain.clone()
    };
    assert_eq!(kind(&no_tangent, touch_from, touch_at), None);
    assert_eq!(
        kind(&no_tangent, square_from, square_at),
        Some(SnapKind::Perpendicular)
    );
    let no_square = SnapOptions {
        perpendicular: false,
        ..plain
    };
    assert_eq!(
        kind(&no_square, touch_from, touch_at),
        Some(SnapKind::Tangent)
    );
    assert_eq!(kind(&no_square, square_from, square_at), None);
}

/// Snapping with only the geometry's own points: no lining up, no material points.
fn bare() -> SnapOptions {
    SnapOptions {
        job_center_and_corners: false,
        smart_snapping: false,
        extension: false,
        ..SnapOptions::default()
    }
}

#[test]
fn an_arc_snaps_to_its_quarter_points_within_its_sweep() {
    use std::f64::consts::FRAC_1_SQRT_2;
    let c = Point::new(50.0, 50.0);
    // from 45° round to 225°: the 90° and 180° points are on it, 0° and 270° are not
    let arc = crate::geometry::Path {
        start: c + Point::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2) * 10.0,
        segments: vec![Segment::Arc {
            to: c - Point::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2) * 10.0,
            center: c,
            ccw: true,
        }],
        closed: false,
    };
    let doc = document_with(vec![arc]);
    let s = bare();
    let hit = s
        .find(&doc, None, Point::new(40.3, 50.2), 1.0)
        .expect("a snap");
    assert_eq!(hit.kind, SnapKind::Quadrant);
    assert!(hit.at.distance(Point::new(40.0, 50.0)) < 1e-9, "{hit:?}");
    let id = *doc.vectors.keys().next().expect("the arc");
    assert_eq!(
        hit.on,
        Some(Anchor::Quadrant {
            vector: id,
            span: 0,
            quarter: 2
        })
    );
    let top = s
        .find(&doc, None, Point::new(50.2, 59.7), 1.0)
        .expect("a snap");
    assert_eq!(top.kind, SnapKind::Quadrant);
    assert_eq!(
        s.find(&doc, None, Point::new(60.2, 50.1), 1.0),
        None,
        "off the arc"
    );
    let off = SnapOptions {
        quadrants: false,
        ..s
    };
    assert_eq!(off.find(&doc, None, Point::new(40.3, 50.2), 1.0), None);
}

#[test]
fn crossing_spans_snap_to_where_they_cross() {
    use crate::geometry::Path;
    let doc = document_with(vec![
        Path::polyline(&[Point::new(0.0, 10.0), Point::new(40.0, 10.0)], false),
        Path::polyline(&[Point::new(10.0, 0.0), Point::new(10.0, 40.0)], false),
        Path::circle(Point::new(70.0, 50.0), 10.0),
        Path::polyline(&[Point::new(50.0, 55.0), Point::new(90.0, 55.0)], false),
    ]);
    let s = SnapOptions {
        object_centers: false,
        ..bare()
    };
    let hit = s
        .find(&doc, None, Point::new(10.3, 9.6), 1.0)
        .expect("a snap");
    assert_eq!(hit.kind, SnapKind::Intersection);
    assert!(hit.at.distance(Point::new(10.0, 10.0)) < 1e-9, "{hit:?}");
    // a line across a circle: within a ten-thousandth of a millimetre
    let cross = Point::new(70.0 - 75.0_f64.sqrt(), 55.0);
    let hit = s
        .find(&doc, None, cross + Point::new(0.4, 0.3), 1.0)
        .expect("a snap");
    assert_eq!(hit.kind, SnapKind::Intersection);
    assert!(hit.at.distance(cross) < 1e-4, "{hit:?}");
    // where a line ends on another is its end, not a crossing
    let t = document_with(vec![
        Path::polyline(&[Point::new(0.0, 10.0), Point::new(40.0, 10.0)], false),
        Path::polyline(&[Point::new(30.0, 10.0), Point::new(30.0, 40.0)], false),
    ]);
    let hit = s
        .find(&t, None, Point::new(30.2, 10.2), 1.0)
        .expect("a snap");
    assert_eq!(hit.kind, SnapKind::End);
    let off = SnapOptions {
        intersections: false,
        ..s
    };
    assert_eq!(off.find(&doc, None, Point::new(10.3, 9.6), 1.0), None);
}

/// Snap options with only the Intersection snap of the points on shapes, so nothing else
/// near a crossing (an end, a middle, a quadrant) can answer for it.
fn crossings_only() -> SnapOptions {
    SnapOptions {
        object_centers: false,
        span_end_points: false,
        span_mid_points: false,
        arc_centers: false,
        quadrants: false,
        ..bare()
    }
}

/// An arch from (0, 0) to (30, 0), 15 mm high at its middle.
fn arch() -> crate::geometry::Path {
    crate::geometry::Path {
        start: Point::new(0.0, 0.0),
        segments: vec![Segment::Cubic {
            c1: Point::new(10.0, 20.0),
            c2: Point::new(20.0, 20.0),
            to: Point::new(30.0, 0.0),
        }],
        closed: false,
    }
}

#[test]
fn lines_and_arcs_snap_where_they_cross_and_not_where_only_running_on_would_meet() {
    use crate::geometry::Path;
    let s = crossings_only();
    let arc = |from: Point, to: Point, center: Point| Path {
        start: from,
        segments: vec![Segment::Arc {
            to,
            center,
            ccw: true,
        }],
        closed: false,
    };
    let doc = document_with(vec![
        // line across line, at (10, 10)
        Path::polyline(&[Point::new(0.0, 10.0), Point::new(40.0, 10.0)], false),
        Path::polyline(&[Point::new(10.0, 0.0), Point::new(10.0, 40.0)], false),
        // a quarter arc round (100, 0) from 0° to 90°, crossed by the line x = 105
        arc(
            Point::new(110.0, 0.0),
            Point::new(100.0, 10.0),
            Point::new(100.0, 0.0),
        ),
        Path::polyline(&[Point::new(105.0, -20.0), Point::new(105.0, 20.0)], false),
        // two circles 12 mm apart, crossing at (206, ±8)
        Path::circle(Point::new(200.0, 0.0), 10.0),
        Path::circle(Point::new(212.0, 0.0), 10.0),
        // a bow tie: one shape crossing itself at (305, 5)
        Path::polyline(
            &[
                Point::new(300.0, 0.0),
                Point::new(310.0, 10.0),
                Point::new(310.0, 0.0),
                Point::new(300.0, 10.0),
            ],
            false,
        ),
    ]);
    let near = |at: Point, want: Point| {
        let hit = s.find(&doc, None, at, 1.0).expect("a snap");
        assert_eq!(hit.kind, SnapKind::Intersection, "{hit:?}");
        assert!(hit.at.distance(want) < 1e-9, "{hit:?} wanted {want:?}");
    };
    near(Point::new(10.3, 9.6), Point::new(10.0, 10.0));
    near(Point::new(105.2, 8.4), Point::new(105.0, 75.0_f64.sqrt()));
    near(Point::new(206.3, 7.7), Point::new(206.0, 8.0));
    near(Point::new(205.8, -8.4), Point::new(206.0, -8.0));
    near(Point::new(305.3, 5.2), Point::new(305.0, 5.0));

    // only running on would make them meet: no crossing, so no snap
    let apart = document_with(vec![
        // a line stopping 10 mm short of an upright one
        Path::polyline(&[Point::new(0.0, 0.0), Point::new(10.0, 0.0)], false),
        Path::polyline(&[Point::new(20.0, -5.0), Point::new(20.0, 15.0)], false),
        // a line meeting the quarter arc's circle at 180°, where the arc isn't
        arc(
            Point::new(110.0, 0.0),
            Point::new(100.0, 10.0),
            Point::new(100.0, 0.0),
        ),
        Path::polyline(&[Point::new(80.0, 0.0), Point::new(95.0, 0.0)], false),
    ]);
    assert_eq!(s.find(&apart, None, Point::new(20.2, 0.3), 1.0), None);
    assert_eq!(s.find(&apart, None, Point::new(90.2, 0.3), 1.0), None);
    assert_eq!(s.find(&apart, None, Point::new(90.0, 0.0), 1.0), None);
}

#[test]
fn curves_snap_where_they_cross_a_line_or_another_curve() {
    use crate::geometry::{Path, polyline_distance};
    let s = crossings_only();
    let line = Path::polyline(&[Point::new(-5.0, 10.0), Point::new(45.0, 10.0)], false);
    // the arch moved 12 mm along: the two cross once, at x = 21
    let moved = arch().transformed(&glam::DAffine2::from_translation(Point::new(12.0, 0.0)));
    let doc = document_with(vec![arch(), line.clone(), moved.clone()]);
    let on_both = |at: Point, a: &Path, b: &Path| {
        let hit = s.find(&doc, None, at, 1.0).expect("a snap");
        assert_eq!(hit.kind, SnapKind::Intersection, "{hit:?}");
        for p in [a, b] {
            assert!(
                polyline_distance(&p.flatten(1e-6), hit.at) < 1e-3,
                "{hit:?}"
            );
        }
        hit.at
    };
    // the arch rises through y = 10 once each side of its top
    let left = on_both(Point::new(6.5, 10.2), &arch(), &line);
    assert!((left.y - 10.0).abs() < 1e-9, "{left:?}");
    let right = on_both(Point::new(23.5, 9.8), &arch(), &line);
    assert!(
        (right.x - (30.0 - left.x)).abs() < 1e-3,
        "mirrored: {right:?}"
    );
    // the arch and its copy cross halfway between their tops, where they are as high
    let cross = on_both(Point::new(21.2, 12.4), &arch(), &moved);
    assert!((cross.x - 21.0).abs() < 1e-3, "{cross:?}");
}

#[test]
fn a_curve_lying_along_another_is_no_crossing_all_the_way_along() {
    use crate::geometry::Path;
    let snaps = crossings_only();
    // the arch drawn twice (the same way and back the other), and its first part on its
    // own, cut at t = 0.6 (de Casteljau: the points between the control points, and so on)
    let Segment::Cubic { c1, c2, to } = arch().segments[0] else {
        panic!("the arch is a curve")
    };
    let p0 = arch().start;
    let between =
        |q: &[Point]| -> Vec<Point> { q.windows(2).map(|w| w[0].lerp(w[1], 0.6)).collect() };
    let once = between(&[p0, c1, c2, to]);
    let twice = between(&once);
    let part = Path {
        start: p0,
        segments: vec![Segment::Cubic {
            c1: once[0],
            c2: twice[0],
            to: between(&twice)[0],
        }],
        closed: false,
    };
    for twin in [arch(), arch().reversed(), part] {
        let doc = document_with(vec![arch(), twin]);
        for k in 1..10 {
            let along = crate::snap::span_at(p0, arch().segments[0], f64::from(k) / 20.0);
            let hit = snaps.find(&doc, None, along + Point::new(0.05, 0.05), 1.0);
            assert_eq!(hit, None, "at {along:?}");
        }
    }
    // a quarter circle, and the Bézier curve an imported file draws it with: a hair apart,
    // so they may cross, but only at a grazing angle
    let k = 0.552_284_75 * 10.0;
    let curve = Path {
        start: Point::new(10.0, 0.0),
        segments: vec![Segment::Cubic {
            c1: Point::new(10.0, k),
            c2: Point::new(k, 10.0),
            to: Point::new(0.0, 10.0),
        }],
        closed: false,
    };
    let quarter = Path {
        start: Point::new(10.0, 0.0),
        segments: vec![Segment::Arc {
            to: Point::new(0.0, 10.0),
            center: Point::new(0.0, 0.0),
            ccw: true,
        }],
        closed: false,
    };
    let doc = document_with(vec![quarter.clone(), curve]);
    for k in 1..10 {
        let along = span_at(quarter.start, quarter.segments[0], f64::from(k) / 10.0);
        assert_eq!(snaps.find(&doc, None, along, 1.0), None, "at {along:?}");
    }
}

#[test]
fn nearest_snaps_onto_a_span_when_no_point_is_near_and_starts_off() {
    let doc = document_with(vec![crate::geometry::Path::circle(
        Point::new(50.0, 50.0),
        10.0,
    )]);
    let at = Point::new(57.4, 57.4);
    assert_eq!(bare().find(&doc, None, at, 1.0), None, "off by default");
    let s = SnapOptions {
        nearest: true,
        ..bare()
    };
    let hit = s.find(&doc, None, at, 1.0).expect("a snap");
    assert_eq!(hit.kind, SnapKind::Nearest);
    let on = Point::new(50.0, 50.0) + Point::new(1.0, 1.0).normalize() * 10.0;
    assert!(hit.at.distance(on) < 1e-4, "{hit:?}");
    // a point snap near by wins
    let hit = s
        .find(&doc, None, Point::new(59.8, 50.5), 1.0)
        .expect("a snap");
    assert_eq!(hit.kind, SnapKind::End);
}

#[test]
fn extension_runs_on_past_a_spans_end_with_its_own_tick() {
    let doc = document_with(vec![crate::geometry::Path::polyline(
        &[Point::new(0.0, 0.0), Point::new(10.0, 10.0)],
        false,
    )]);
    let s = SnapOptions {
        extension: true,
        ..bare()
    };
    let hit = s
        .find(&doc, None, Point::new(20.3, 19.8), 1.0)
        .expect("a snap");
    assert_eq!(hit.kind, SnapKind::Extension);
    assert!(hit.at.distance(Point::new(20.05, 20.05)) < 1e-9, "{hit:?}");
    // back past the start too
    let back = s
        .find(&doc, None, Point::new(-5.2, -4.9), 1.0)
        .expect("a snap");
    assert_eq!(back.kind, SnapKind::Extension);
    // square to the end is lining up, which is Smart snapping's
    assert_eq!(s.find(&doc, None, Point::new(16.1, 3.8), 1.0), None);
    let off = SnapOptions {
        extension: false,
        ..s
    };
    assert_eq!(off.find(&doc, None, Point::new(20.3, 19.8), 1.0), None);
}

#[test]
fn every_kind_has_a_label_and_words() {
    for k in SnapKind::ALL {
        assert!(!k.label().is_empty() && !k.explain().is_empty(), "{k:?}");
    }
}

#[test]
fn crossings_nearest_and_extension_snaps_carry_what_keeps_them() {
    use crate::geometry::Path;
    let doc = document_with(vec![
        Path::polyline(&[Point::new(0.0, 10.0), Point::new(40.0, 10.0)], false),
        Path::polyline(&[Point::new(10.0, 0.0), Point::new(10.0, 40.0)], false),
    ]);
    let [a, b] = doc.vectors.keys().copied().collect::<Vec<_>>()[..] else {
        panic!()
    };
    let s = SnapOptions {
        nearest: true,
        object_centers: false,
        ..bare()
    };
    let cross = s
        .find(&doc, None, Point::new(10.3, 9.6), 1.0)
        .expect("a snap");
    assert_eq!(
        cross.on,
        Some(Anchor::Intersection {
            vector: a,
            span: 0,
            other: b,
            other_span: 0
        })
    );
    let along = s
        .find(&doc, None, Point::new(30.0, 10.4), 1.0)
        .expect("a snap");
    assert_eq!(along.kind, SnapKind::Nearest);
    assert_eq!(
        along.on,
        Some(Anchor::Along {
            vector: a,
            span: 0,
            t: 0.75
        })
    );
    let on = SnapOptions {
        extension: true,
        ..s
    };
    let past = on
        .find(&doc, None, Point::new(45.0, 10.3), 1.0)
        .expect("a snap");
    assert_eq!(past.kind, SnapKind::Extension);
    let Some(Anchor::Extension {
        vector,
        at_end,
        past,
        ..
    }) = past.on
    else {
        panic!("{past:?}")
    };
    assert_eq!((vector, at_end), (a, true));
    assert!((past - 5.0).abs() < 1e-9);
}

#[test]
fn a_lined_up_snap_names_the_points_it_lines_up_with() {
    // a square from (10, 10) to (30, 30)
    let doc = document_with(vec![square(10.0, 10.0, 20.0)]);
    let s = SnapOptions {
        job_center_and_corners: false,
        ..SnapOptions::default()
    };
    let hit = s.find(&doc, None, Point::new(30.4, 50.0), 1.0).unwrap();
    assert_eq!(hit.kind, SnapKind::Aligned);
    assert_eq!(hit.at, Point::new(30.0, 50.0));
    let lit = s.lined_up_with(&doc, hit.at);
    // straight below, the nearest point on that line: the square's top right corner
    assert_eq!(lit, [Point::new(30.0, 30.0)]);
    // level with the bottom, off to the right: the nearest point along that line
    assert_eq!(
        s.lined_up_with(&doc, Point::new(50.0, 10.0)),
        [Point::new(30.0, 10.0)]
    );
    // of the middles and the centre on one line, the nearest
    let lit = s.lined_up_with(&doc, Point::new(20.0, 60.0));
    assert_eq!(
        lit,
        [Point::new(20.0, 30.0)],
        "straight below only: {lit:?}"
    );
    let lit = s.lined_up_with(&doc, Point::new(50.0, 20.0));
    assert_eq!(lit, [Point::new(30.0, 20.0)], "across only: {lit:?}");
    let lit = s.lined_up_with(&doc, Point::new(70.0, 70.0));
    assert!(lit.is_empty(), "nothing lines up: {lit:?}");
    let off = SnapOptions {
        smart_snapping: false,
        ..s
    };
    assert!(
        off.lined_up_with(&doc, hit.at).is_empty(),
        "smart snapping off"
    );
}
