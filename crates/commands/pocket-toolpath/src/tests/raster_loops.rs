//! Trochoidal loops along raster rows: the path (rows) and the motion along it (loops)
//! chosen apart.

use super::*;

fn raster_loops(size: f64, raster_angle: f64) -> Toolpath {
    let p = Params {
        strategy: Strategy::Raster,
        motion: Motion::Trochoidal,
        raster_angle,
        ..Params::default()
    };
    pocket(size, &p).unwrap()
}

/// The cut points at depth `z`, in order.
fn cuts_at(tp: &Toolpath, z: f64) -> Vec<Point> {
    tp.moves
        .iter()
        .filter(|m| m.kind == MoveKind::Cut && (m.to.z - z).abs() < 1e-9)
        .map(|m| m.to.truncate())
        .collect()
}

#[test]
fn loops_on_raster_rows_clear_the_whole_pocket_and_stay_inside_it() {
    for angle in [0.0, 30.0, 90.0] {
        for size in [20.0, 40.0] {
            let tp = raster_loops(size, angle);
            assert_clears_and_stays_inside(&tp, size, &format!("loops on rows {angle}° {size} mm"));
        }
    }
}

#[test]
fn loops_on_raster_rows_follow_the_rows_not_the_rings() {
    // each loop's middle (the mean of a loop's worth of points) moves along the rows: at 0°
    // mostly along X, at 90° mostly along Y; offset loops go round, as much one as the other
    let along = |tp: &Toolpath| -> (f64, f64) {
        let at = cuts_at(tp, -3.0);
        let middles: Vec<Point> = at
            .as_chunks::<24>()
            .0
            .iter()
            .map(|c| c.iter().copied().sum::<Point>() / 24.0)
            .collect();
        middles.windows(2).fold((0.0, 0.0), |(x, y), w| {
            let d = w[1] - w[0];
            (x + d.x.abs(), y + d.y.abs())
        })
    };
    let (x, y) = along(&raster_loops(40.0, 0.0));
    assert!(x > 3.0 * y, "0°: {x} along X, {y} along Y");
    let (x, y) = along(&raster_loops(40.0, 90.0));
    assert!(y > 3.0 * x, "90°: {x} along X, {y} along Y");
}

#[test]
fn loops_on_raster_rows_never_cut_straight_across_uncut_stock() {
    // the step from one row to the next loops along the wall too: away from the pass round
    // the edge, no cut at depth is longer than a loop
    let r = Tool::default().diameter / 2.0;
    let size = 40.0;
    let on_edge = |p: Point| {
        [p.x - r, size - r - p.x, p.y - r, size - r - p.y]
            .iter()
            .any(|d| d.abs() < 0.05)
    };
    let tp = raster_loops(size, 0.0);
    let (radius, _) = powerwhittle_core::entry::Loops::default().sized(Tool::default().diameter);
    // one cut after another at depth, with no lift between
    let at_depth = |m: &Move| (m.to.z + 3.0).abs() < 1e-9;
    let cuts = tp
        .moves
        .windows(2)
        .filter(|w| w[1].kind == MoveKind::Cut && at_depth(&w[0]) && at_depth(&w[1]));
    for w in cuts {
        let w = [w[0].to.truncate(), w[1].to.truncate()];
        let long = w[0].distance(w[1]);
        assert!(
            long <= 2.0 * radius || (on_edge(w[0]) && on_edge(w[1])),
            "a straight cut {long} mm long from {:?} to {:?}",
            w[0],
            w[1]
        );
    }
}

#[test]
fn loops_on_raster_rows_turn_the_climb_way() {
    // counterclockwise loops are climb with the spindle turning clockwise
    let at = cuts_at(&raster_loops(30.0, 0.0), -3.0);
    let bending: f64 = at
        .windows(3)
        .map(|w| (w[1] - w[0]).perp_dot(w[2] - w[1]).signum())
        .sum();
    assert!(bending > 0.0, "bends {bending}");
}
