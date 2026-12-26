use super::*;
use crate::testing::square;

const R: f64 = 3.0;
const BITE: f64 = 0.9;

fn clearing(region: &[Path]) -> Clearing<'_> {
    Clearing {
        region,
        cleared: &[],
        radius: R,
        bite: BITE,
        climb: true,
    }
}

/// Where the bit's center may go for a pocket of `shapes` (a shape inside another an island).
fn centre_region(shapes: &[Path]) -> Vec<Path> {
    polygon::offset_regions(&polygon::regions(shapes), -R, Corners::Round)
}

/// The tool center's path through `pieces`, a polyline per piece that moves at depth,
/// with whether it is a cut.
fn runs(pieces: &[Piece]) -> Vec<(Vec<Point>, bool)> {
    let mut out = vec![];
    let mut at: Option<Point> = None;
    for piece in pieces {
        match piece {
            Piece::Enter(p) | Piece::Jump(p) => at = Some(*p),
            Piece::Cut(points) | Piece::Link(points) => {
                let mut run: Vec<Point> = at.into_iter().collect();
                run.extend(points);
                at = run.last().copied();
                out.push((run, matches!(piece, Piece::Cut(_))));
            }
        }
    }
    out
}

/// Cutting simulated on a fine grid of its own: the most engagement anywhere (in degrees,
/// the leading half of the edge) where the cut is wider than the bite, leaving out the
/// spirals in from each entry; the most material one link takes (mm²); and how thick
/// the material left within the bit's reach of `region` is.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)]
fn simulate(region: &[Path], pieces: &[Piece], bite: f64) -> (f64, f64, f64) {
    let cell = 0.08;
    let reach = polygon::offset_regions(region, R, Corners::Round);
    let rings: Vec<Vec<Point>> = reach.iter().map(cut_points).collect();
    let (lo, hi) = rings.iter().flatten().fold(
        (Point::splat(f64::MAX), Point::splat(f64::MIN)),
        |(lo, hi), &p| (lo.min(p), hi.max(p)),
    );
    let grid = Grid::new(lo - Point::splat(1.0), hi + Point::splat(1.0), cell);
    let mut material = grid.fill(&rings);
    let k = (R / cell).ceil() as i64 + 1;
    let disk: Vec<(i64, i64)> = (-k..=k)
        .flat_map(|j| (-k..=k).map(move |i| (i, j)))
        .collect();
    let under = |p: Point| -> Vec<usize> {
        let (ci, cj) = grid.at(p);
        disk.iter()
            .filter_map(|&(i, j)| grid.index((ci + i, cj + j)))
            .filter(|&n| grid.centre(n).distance(p) <= R)
            .collect()
    };
    let edge: Vec<Point> = (0..360)
        .map(|a| Point::from_angle(f64::from(a).to_radians()))
        .collect();
    // degrees of the leading half of the edge in material that this step cuts
    let engaged = |material: &Vec<bool>, p: Point, d: Point| {
        edge.iter()
            .filter(|e| e.dot(d) >= 0.0)
            .filter_map(|e| grid.index(grid.at(p + (R - 0.5 * cell) * *e)))
            .filter(|&n| material[n] && grid.centre(n).distance(p) <= R)
            .count() as f64
    };
    let enters: Vec<Point> = pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Enter(p) => Some(*p),
            _ => None,
        })
        .collect();
    let target = engagement_for(bite, R);
    let (mut worst, mut worst_link) = (0.0_f64, 0.0_f64);
    for (run, is_cut) in runs(pieces) {
        for n in under(run[0]) {
            material[n] = false;
        }
        // what a link takes, all told: it may graze, never cut
        let mut link_took = 0.0;
        // the material taken over the last few steps, for how wide the cut is
        let mut recent = std::collections::VecDeque::<(f64, f64)>::default();
        for w in run.windows(2) {
            let d = (w[1] - w[0]).normalize_or_zero();
            let n = (w[0].distance(w[1]) / cell).ceil().max(1.0) as usize;
            let len = w[0].distance(w[1]) / n as f64;
            for s in 1..=n {
                let p = w[0].lerp(w[1], s as f64 / n as f64);
                let e = engaged(&material, p, d);
                let mut gone = 0.0;
                for k in under(p) {
                    if material[k] {
                        material[k] = false;
                        gone += cell * cell;
                    }
                }
                recent.push_back((gone, len));
                if recent.len() > 6 {
                    recent.pop_front();
                }
                let (area, along) = recent
                    .iter()
                    .fold((0.0, 0.0), |(a, l), &(g, s)| (a + g, l + s));
                let width = area / along.max(1e-9);
                if !is_cut {
                    link_took += gone;
                    worst_link = worst_link.max(link_took);
                } else if enters.iter().all(|c| c.distance(p) > 1.5 * R) {
                    // overloaded: the edge deep in material and the cut wide too
                    let load = if width > 1.2 * bite { e } else { e.min(target) };
                    worst = worst.max(load);
                }
            }
        }
    }
    // material the bit could reach, by a clear margin, that is still there
    let inside_reach: Vec<Vec<Point>> = polygon::offset_regions(region, R - 0.2, Corners::Round)
        .iter()
        .map(cut_points)
        .collect();
    let reachable = grid.fill(&inside_reach);
    // how thick the thickest of what is left is: from each cell left to the nearest cut
    let cut: Vec<bool> = material.iter().map(|&m| !m).collect();
    let near_cut = grid.nearest(&cut);
    let left = (0..grid.len())
        .filter(|&n| material[n] && reachable[n])
        .filter_map(|n| near_cut[n])
        .map(|(a, b)| f64::from(a).hypot(f64::from(b)) * cell)
        .fold(0.0, f64::max);
    (worst, worst_link, left)
}

fn check(name: &str, region: &[Path], pieces: &[Piece]) {
    check_bite(name, region, pieces, BITE);
}

fn check_bite(name: &str, region: &[Path], pieces: &[Piece], bite: f64) {
    assert!(!pieces.is_empty(), "{name}: nothing cut");
    let (worst, worst_link, left) = simulate(region, pieces, bite);
    let target = engagement_for(bite, R);
    assert!(
        worst <= target + 12.0,
        "{name}: a bite of {worst}° (target {target}°)"
    );
    assert!(
        worst_link <= 0.5,
        "{name}: a link cuts {worst_link} mm² away"
    );
    // what is left (in corners the bite can't reach) is thinner than a bite: the wall's
    // own pass takes it
    assert!(left <= bite, "{name}: material {left} mm thick left");
    // never outside where the center may go
    let rings: Vec<Vec<Point>> = polygon::offset_regions(region, 0.01, Corners::Round)
        .iter()
        .map(cut_points)
        .collect();
    for (run, _) in runs(pieces) {
        for p in run {
            assert!(crate::geometry::inside(&rings, p), "{name}: {p} outside");
        }
    }
}

#[test]
fn the_check_sees_a_full_width_slot() {
    let region = centre_region(&[square(0.0, 0.0, 40.0)]);
    let p = Point::new;
    let slot = [
        Piece::Enter(p(5.0, 20.0)),
        Piece::Cut(vec![p(5.0, 20.0), p(35.0, 20.0)]),
    ];
    let (worst, _, left) = simulate(&region, &slot, BITE);
    assert!(worst > 100.0, "a slot reads as {worst}°");
    assert!(left > 5.0, "{left} mm left");
}

#[test]
fn a_square_pocket_is_cleared_with_the_bite_held() {
    let region = centre_region(&[square(0.0, 0.0, 40.0)]);
    check("square", &region, &clear(&clearing(&region)));
}

#[test]
fn a_wider_bite_is_held_too() {
    // a quarter of the bit: what Pocket takes with a usual 40 % stepover
    let region = centre_region(&[square(0.0, 0.0, 40.0)]);
    let c = Clearing {
        bite: 1.5,
        ..clearing(&region)
    };
    check_bite("quarter", &region, &clear(&c), 1.5);
}

#[test]
fn an_l_shaped_pocket_with_an_inside_corner() {
    let p = Point::new;
    let l = Path::polyline(
        &[
            p(0.0, 0.0),
            p(60.0, 0.0),
            p(60.0, 20.0),
            p(25.0, 20.0),
            p(25.0, 45.0),
            p(0.0, 45.0),
        ],
        true,
    );
    let region = centre_region(&[l]);
    check("L", &region, &clear(&clearing(&region)));
}

#[test]
fn an_island_is_gone_round() {
    let region = centre_region(&[square(0.0, 0.0, 40.0), square(15.0, 15.0, 10.0)]);
    let pieces = clear(&clearing(&region));
    check("island", &region, &pieces);
    // the bit's center stays a radius from the island (15..25 square)
    for (run, _) in runs(&pieces) {
        for q in run {
            let off = (q - Point::splat(20.0)).abs() - Point::splat(5.0);
            let gap = off.max(Point::ZERO).length();
            assert!(gap >= R - 0.05, "{q} is {gap} mm from the island");
        }
    }
}

#[test]
fn a_narrow_neck_between_two_rooms() {
    let p = Point::new;
    // two 20 mm rooms joined by a neck 8 mm wide (the bit is 6 mm)
    let shape = Path::polyline(
        &[
            p(0.0, 0.0),
            p(20.0, 0.0),
            p(20.0, 6.0),
            p(30.0, 6.0),
            p(30.0, 0.0),
            p(50.0, 0.0),
            p(50.0, 20.0),
            p(30.0, 20.0),
            p(30.0, 14.0),
            p(20.0, 14.0),
            p(20.0, 20.0),
            p(0.0, 20.0),
        ],
        true,
    );
    let region = centre_region(&[shape]);
    check("neck", &region, &clear(&clearing(&region)));
}

#[test]
fn a_slot_two_bits_wide() {
    let p = Point::new;
    let slot = Path::polyline(
        &[p(0.0, 0.0), p(60.0, 0.0), p(60.0, 12.0), p(0.0, 12.0)],
        true,
    );
    let region = centre_region(&[slot]);
    check("slot", &region, &clear(&clearing(&region)));
}

#[test]
fn a_narrow_channel_is_swept_end_to_end_in_loops_from_wall_to_wall() {
    let p = Point::new;
    // 20 mm wide narrowing to 12 over 100 mm: the bit's center has 7 to 3 mm either side
    let taper = Path::polyline(
        &[p(0.0, 0.0), p(100.0, 4.0), p(100.0, 16.0), p(0.0, 20.0)],
        true,
    );
    let region = centre_region(&[taper]);
    let pieces = clear(&clearing(&region));
    check("taper", &region, &pieces);
    // one cut runs nearly the whole length, without a link or a lift
    let Some(Piece::Cut(sweep)) = pieces.get(1) else {
        panic!("no sweep first: {:?}", pieces.first());
    };
    let (lo, hi) = sweep.iter().fold((f64::MAX, f64::MIN), |(lo, hi), q| {
        (lo.min(q.x), hi.max(q.x))
    });
    assert!(hi - lo > 80.0, "the sweep runs {lo}..{hi}");
    // its loops touch both walls: wider where the channel is
    let across = |x: f64| {
        let near: Vec<f64> = sweep
            .iter()
            .filter(|q| (q.x - x).abs() < 1.0)
            .map(|q| q.y)
            .collect();
        near.iter().copied().fold(f64::MIN, f64::max)
            - near.iter().copied().fold(f64::MAX, f64::min)
    };
    assert!(
        across(15.0) > 2.0 * 6.0,
        "{} across near the wide end",
        across(15.0)
    );
    assert!(across(85.0) < across(15.0), "loops shrink where it narrows");
}

#[test]
fn the_sweeps_loops_reach_wall_to_wall_turning_the_cut_direction() {
    let p = Point::new;
    let slot = Path::polyline(
        &[p(0.0, 0.0), p(80.0, 0.0), p(80.0, 12.0), p(0.0, 12.0)],
        true,
    );
    let region = centre_region(&[slot]);
    for climb in [true, false] {
        let c = Clearing {
            climb,
            ..clearing(&region)
        };
        let pieces = clear(&c);
        let Some(Piece::Cut(sweep)) = pieces.get(1) else {
            panic!("no sweep");
        };
        // the slot's middle line is y = 6, its loops reach 3 mm either side of it: wall to
        // wall, never past
        let loops: Vec<&Point> = sweep.iter().filter(|q| q.x > 20.0 && q.x < 60.0).collect();
        assert!(loops.len() > 100);
        for q in &loops {
            assert!((q.y - 6.0).abs() <= 3.0 + 1e-6, "{q} off the loops");
        }
        // D-shaped: straight back across, shorter than a whole circle each loop
        let along: f64 = sweep
            .windows(2)
            .filter(|w| w[0].x > 20.0 && w[1].x < 60.0)
            .map(|w| w[0].distance(w[1]))
            .sum();
        let circles = 40.0 / BITE * TAU * 3.0;
        assert!(
            along < 0.92 * circles,
            "{along} mm against {circles} in circles"
        );
        // turning counterclockwise to climb: z of each turn's cross product is positive
        let turning: f64 = sweep
            .windows(3)
            .map(|w| (w[1] - w[0]).perp_dot(w[2] - w[1]))
            .sum();
        assert_eq!(turning > 0.0, climb, "climb {climb} turns {turning}");
    }
}

#[test]
fn it_says_which_step_it_is_on_and_that_some_take_longer() {
    let p = Point::new;
    let slot = Path::polyline(
        &[p(0.0, 0.0), p(80.0, 0.0), p(80.0, 12.0), p(0.0, 12.0)],
        true,
    );
    let region = centre_region(&[slot]);
    let progress = crate::progress::Progress::new();
    let pieces = progress.track(|| clear(&clearing(&region)));
    assert_ne!(pieces, vec![]);
    assert_eq!(progress.stage(), "Adaptive: clearing the wider areas");
    assert!(
        progress.note().contains("take longer"),
        "{}",
        progress.note()
    );
    let done = progress.fraction().unwrap_or(0.0);
    assert!(done > 0.9, "the bar got to {done}");
    // asked to stop, it stops where it is
    let stopped = crate::progress::Progress::new();
    stopped.cancel();
    let few = stopped.track(|| clear(&clearing(&region)));
    assert!(
        few.len() < pieces.len(),
        "{} of {}",
        few.len(),
        pieces.len()
    );
}

#[test]
fn separate_pockets_each_get_an_entry() {
    let region = centre_region(&[square(0.0, 0.0, 20.0), square(30.0, 0.0, 20.0)]);
    let pieces = clear(&clearing(&region));
    check("two", &region, &pieces);
    let enters = pieces
        .iter()
        .filter(|p| matches!(p, Piece::Enter(_)))
        .count();
    assert_eq!(enters, 2);
}

#[test]
fn material_already_cleared_is_not_cut_again() {
    let region = centre_region(&[square(0.0, 0.0, 30.0)]);
    let all = [square(-5.0, -5.0, 40.0)];
    let c = Clearing {
        cleared: &all,
        ..clearing(&region)
    };
    assert_eq!(clear(&c), vec![]);
}

#[test]
fn nothing_to_clear_when_the_bit_does_not_fit() {
    assert_eq!(clear(&clearing(&[])), vec![]);
}

/// How many cuts `pieces` has.
fn cuts(pieces: &[Piece]) -> usize {
    pieces.iter().filter(|p| matches!(p, Piece::Cut(_))).count()
}

#[test]
fn corners_are_cleared_in_a_few_arcs_from_wall_to_wall() {
    // issue 1121: a 1 inch square, a 6 mm bit, a 20 % bite, 0.25 mm left on the wall;
    // each corner took many short slices into it, with a link back after each
    let region = polygon::offset_regions(
        &polygon::regions(&[square(0.0, 0.0, 25.4)]),
        -(R + 0.254),
        Corners::Round,
    );
    let c = Clearing {
        bite: 1.2,
        ..clearing(&region)
    };
    let pieces = clear(&c);
    check_bite("inch", &region, &pieces, 1.2);
    // the spiral out, then a handful of arcs in each corner
    let n = cuts(&pieces);
    assert!(n <= 2 + 4 * 4, "{n} cuts");
    // a bigger square: a few arcs a corner, not hundreds of slices
    let region = centre_region(&[square(0.0, 0.0, 40.0)]);
    let n = cuts(&clear(&clearing(&region)));
    assert!(n <= 60, "{n} cuts in the 40 mm square");
}

/// How far each whole loop of the spiral out from `centre` along `cut` strays from a
/// smooth one (mm, root mean square), up to where it gets within `limit` of the center's
/// reach: each loop's distance from `centre` against its angle, less the best fit of a
/// steady growth and a shift of center.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::needless_range_loop
)]
fn roughness(cut: &[Point], centre: Point, limit: f64) -> Vec<f64> {
    let mut turned = 0.0;
    let mut polar: Vec<(f64, f64)> = vec![];
    for w in cut.windows(2) {
        let (a, b) = (w[0] - centre, w[1] - centre);
        if b.length() > limit {
            break;
        }
        if a.length() > 1e-9 {
            turned += a.perp_dot(b).atan2(a.dot(b));
            polar.push((turned.abs(), b.length()));
        }
    }
    let loops = (polar.last().map_or(0.0, |p| p.0) / TAU).floor() as usize;
    (0..loops)
        .map(|n| {
            let lo = n as f64 * TAU;
            let pts: Vec<(f64, f64)> = polar
                .iter()
                .copied()
                .filter(|&(t, _)| t >= lo && t < lo + TAU)
                .collect();
            // least squares for r = a + b t + c cos t + d sin t
            let row = |t: f64| [1.0, t - lo, t.cos(), t.sin()];
            let mut m = [[0.0; 5]; 4];
            for &(t, r) in &pts {
                let f = row(t);
                for i in 0..4 {
                    for j in 0..4 {
                        m[i][j] += f[i] * f[j];
                    }
                    m[i][4] += f[i] * r;
                }
            }
            for i in 0..4 {
                let p = m[i][i];
                for j in i..5 {
                    m[i][j] /= p;
                }
                for k in 0..4 {
                    if k != i {
                        let f = m[k][i];
                        for j in i..5 {
                            m[k][j] -= f * m[i][j];
                        }
                    }
                }
            }
            let fit = |t: f64| (0..4).map(|i| m[i][4] * row(t)[i]).sum::<f64>();
            let sq: f64 = pts.iter().map(|&(t, r)| (r - fit(t)).powi(2)).sum();
            (sq / pts.len() as f64).sqrt()
        })
        .collect()
}

#[test]
fn the_roughness_check_tells_a_smooth_spiral_from_a_wavy_one() {
    let spiral = |wave: f64| -> Vec<Point> {
        (0..4000)
            .map(|n| {
                let t = f64::from(n) * 0.01;
                let r = 1.0 + BITE * t / TAU + wave * (8.0 * t).sin();
                Point::new(1.0, 2.0) + r * Point::from_angle(t)
            })
            .collect()
    };
    let centre = Point::new(1.1, 2.0); // a little off center: a shift is no wave
    let smooth = roughness(&spiral(0.0), centre, 100.0);
    let wavy = roughness(&spiral(0.1), centre, 100.0);
    assert!(smooth.len() >= 5, "{smooth:?}");
    assert!(smooth.iter().all(|&r| r < 0.02), "{smooth:?}");
    assert!(wavy.iter().all(|&r| r > 0.05), "{wavy:?}");
}

#[test]
fn the_loops_out_stay_smooth_instead_of_passing_waves_on() {
    let cases = [
        (25.4, 1.2, R + 0.254),
        (40.0, BITE, R),
        (60.0, 1.2, R),
        (80.0, 1.5, R),
        (160.0, 1.5, R),
    ];
    for (side, bite, inset) in cases {
        let region = polygon::offset_regions(
            &polygon::regions(&[square(0.0, 0.0, side)]),
            -inset,
            Corners::Round,
        );
        let pieces = clear(&Clearing {
            bite,
            ..clearing(&region)
        });
        let Some(Piece::Enter(centre)) = pieces.first() else {
            panic!("no entry");
        };
        // the spiral and the cut on from it, while they keep clear of the walls
        let cut: Vec<Point> = pieces
            .iter()
            .skip(1)
            .take(2)
            .flat_map(|p| match p {
                Piece::Cut(points) => points.clone(),
                _ => vec![],
            })
            .collect();
        let limit = side / 2.0 - inset - R - bite;
        let r = roughness(&cut, *centre, limit);
        assert!(r.len() >= 4, "{side} mm square: {} loops", r.len());
        // no loop strays more than a few hundredths of a millimeter (on main the outer
        // loops strayed 0.12 by the outside of the 80 mm square, 0.43 of the 160), and the
        // last no more than the first: the waves die away instead of growing
        let most = r.iter().copied().fold(0.0, f64::max);
        assert!(most <= 0.04, "{side} mm square: loops stray {r:.3?} mm");
        let first = r.iter().copied().find(|&x| x > 0.0).unwrap_or(0.0);
        let last = r.last().copied().unwrap_or(0.0);
        assert!(
            last <= first.max(0.03),
            "{side} mm square: the waves grow out {r:.3?}"
        );
    }
}

#[test]
fn the_engagement_for_a_bite() {
    assert!((engagement_for(R, R) - 90.0).abs() < 1e-9);
    assert!((engagement_for(0.0, R)).abs() < 1e-9);
    assert!((engagement_for(2.0 * R, R) - 180.0).abs() < 1e-9);
}

#[test]
fn the_loops_go_round_an_island_and_grow_out_from_it() {
    // issue 1121's star job: a five-point star the pocket goes round, inside a circle,
    // a 6 mm bit at a 0.6 mm bite. Started at the widest spot, the cut space met the star
    // and the wall and left the uncut edge across the gap, swept in nearly 500 short cuts
    // and links; cleared round the star first, the loops go round it and out.
    let p = Point::new;
    let middle = p(189.0, 136.0);
    let star: Vec<Point> = (0..10)
        .map(|n| {
            let r = if n % 2 == 0 { 16.645 } else { 6.658 };
            middle + r * Point::from_angle(FRAC_PI_2 + PI * f64::from(n) / 5.0)
        })
        .collect();
    let circle = Path::circle(middle, 43.024);
    let region = centre_region(&[circle, Path::polyline(&star, true)]);
    let bite = 0.6;
    let pieces = clear(&Clearing {
        bite,
        ..clearing(&region)
    });
    check_bite("star in a circle", &region, &pieces, bite);
    let cuts = pieces.iter().filter(|q| matches!(q, Piece::Cut(_))).count();
    let links: f64 = runs(&pieces)
        .iter()
        .filter(|(_, is_cut)| !is_cut)
        .map(|(run, _)| run.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>())
        .sum();
    assert!(cuts <= 100, "{cuts} cuts");
    assert!(links <= 1000.0, "{links:.0} mm of links");
}
