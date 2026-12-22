//! The knife axis: headings with every move, corners as picked, and never turning the blade
//! standing still in the material.

use super::super::*;
use super::MOST_TURN_PER_MM;
use powerwhittle_core::geometry::Path;
use powerwhittle_core::testing::{document_with, made_toolpath, square};
use powerwhittle_core::toolpath::Toolpath;

fn knife(corners: SharpCorners) -> Params {
    Params {
        blade_turned_by: BladeTurnedBy::KnifeAxis,
        sharp_corners: corners,
        ..Params::default()
    }
}

fn cut(paths: Vec<Path>, p: &Params) -> Toolpath {
    made_toolpath::<DragKnifeToolpath>(paths, p).unwrap()
}

/// Made in a job holding `paths`, all of them selected.
fn cut_in(paths: Vec<Path>, p: &Params) -> Toolpath {
    let doc = document_with(paths);
    let change = DragKnifeToolpath::run(&doc, p).unwrap();
    let mut done = doc.clone();
    done.apply(&change).unwrap();
    done.toolpaths.values().next().unwrap().clone()
}

fn safe() -> f64 {
    powerwhittle_core::document::Job::default().clearance
}

/// A five-pointed star: sharp outside corners and sharp inside ones.
fn star() -> Path {
    let points: Vec<Point> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { 20.0 } else { 8.0 };
            let a = (90.0 + 36.0 * f64::from(i)).to_radians();
            Point::new(r * a.cos(), r * a.sin())
        })
        .collect();
    Path::polyline(&points, true)
}

fn circle() -> Path {
    let points: Vec<Point> = (0..72)
        .map(|i| Point::from_angle(f64::from(i * 5).to_radians()) * 15.0)
        .collect();
    Path::polyline(&points, true)
}

/// Two 45° bends a few ten-thousandths of a millimetre apart, as traced and imported vectors
/// often have: together a sharp corner, though neither bend is sharp alone.
fn tiny_kink() -> Path {
    Path::polyline(
        &[
            Point::new(0.0, 20.0),
            Point::new(10.0, 20.0),
            Point::new(10.0003, 20.0003),
            Point::new(10.0003, 30.0),
        ],
        false,
    )
}

fn open_zigzag() -> Path {
    Path::polyline(
        &[
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(12.0, 1.0),
            Point::new(2.0, 8.0),
            Point::new(12.0, 12.0),
        ],
        false,
    )
}

/// The hard rule: wherever either end of a move is below the safe height, the blade turns
/// only while the knife moves across the material, never standing still.
fn never_turns_standing_still(t: &Toolpath) {
    assert_eq!(t.knife.len(), t.moves.len(), "a heading with every move");
    let safe = safe();
    for (i, w) in t.moves.windows(2).enumerate() {
        let turned = (t.knife[i + 1] - t.knife[i]).abs();
        let lifted = w[0].to.z >= safe - 1e-9 && w[1].to.z >= safe - 1e-9;
        let across = w[0].to.truncate().distance(w[1].to.truncate());
        assert!(
            lifted || turned <= MOST_TURN_PER_MM * across + 1e-9,
            "move {} turns the blade {turned}° standing still at {}",
            i + 1,
            w[1].to
        );
        assert!(turned <= 180.0 + 1e-9, "move {} turns {turned}°", i + 1);
    }
}

#[test]
fn the_blade_never_turns_standing_still_in_the_material() {
    let shapes = || {
        vec![
            square(0.0, 0.0, 10.0),
            star(),
            circle(),
            open_zigzag(),
            tiny_kink(),
        ]
    };
    for corners in [
        SharpCorners::Undercut,
        SharpCorners::Overcut,
        SharpCorners::Loop,
        SharpCorners::Round,
    ] {
        for passes in [1, 3] {
            let p = Params {
                passes,
                ..knife(corners)
            };
            for shape in shapes() {
                never_turns_standing_still(&cut(vec![shape], &p));
            }
            never_turns_standing_still(&cut_in(shapes(), &p));
        }
    }
}

#[test]
fn the_swivel_writes_no_headings_and_cuts_as_before() {
    let t = cut(vec![square(0.0, 0.0, 10.0)], &Params::default());
    assert_eq!(t.knife, Vec::<f64>::new());
}

#[test]
fn the_tip_follows_the_vector_with_no_blade_offset() {
    let line = Path::polyline(&[Point::new(0.0, 0.0), Point::new(0.0, 10.0)], false);
    let t = cut(vec![line], &knife(SharpCorners::Undercut));
    let down = t.moves.iter().find(|m| m.kind == MoveKind::Plunge).unwrap();
    assert!(
        down.to.truncate().distance(Point::ZERO) < 1e-9,
        "{}",
        down.to
    );
    let last_cut = t
        .moves
        .iter()
        .rev()
        .find(|m| m.kind == MoveKind::Cut)
        .unwrap();
    assert!(last_cut.to.truncate().distance(Point::new(0.0, 10.0)) < 1e-9);
    assert!(
        t.knife.iter().all(|h| (h - 90.0).abs() < 1e-9),
        "{:?}",
        t.knife
    );
}

#[test]
fn a_circle_is_cut_in_one_go_turning_a_whole_turn_as_it_goes() {
    let t = cut(vec![circle()], &knife(SharpCorners::Undercut));
    let rapids = t.moves.iter().filter(|m| m.kind == MoveKind::Rapid).count();
    assert_eq!(rapids, 2, "down once and up once");
    let turned = t.knife.last().unwrap() - t.knife.first().unwrap();
    assert!((turned - 360.0).abs() < 6.0, "{turned}");
}

#[test]
fn the_heading_counts_on_past_a_whole_turn_without_snapping_back() {
    let p = Params {
        passes: 3,
        ..knife(SharpCorners::Undercut)
    };
    let t = cut(vec![circle()], &p);
    let turned = t.knife.last().unwrap() - t.knife.first().unwrap();
    assert!(turned > 3.0 * 360.0 - 20.0, "{turned}");
    assert!(t.knife.windows(2).all(|w| (w[1] - w[0]).abs() < 30.0));
}

/// The points cut in the material.
fn cutting(t: &Toolpath) -> Vec<Point> {
    t.moves
        .iter()
        .filter(|m| m.to.z < -1e-9)
        .map(|m| m.to.truncate())
        .collect()
}

fn corners() -> [Point; 4] {
    [
        Point::new(0.0, 0.0),
        Point::new(10.0, 0.0),
        Point::new(10.0, 10.0),
        Point::new(0.0, 10.0),
    ]
}

#[test]
fn undercut_stops_short_of_every_sharp_corner_and_lifts_to_turn() {
    let t = cut(vec![square(0.0, 0.0, 10.0)], &knife(SharpCorners::Undercut));
    for corner in corners() {
        let nearest = cutting(&t)
            .iter()
            .map(|p| p.distance(corner))
            .fold(f64::INFINITY, f64::min);
        assert!((nearest - 0.5).abs() < 1e-9, "{corner}: {nearest}");
    }
    let lifts = t
        .moves
        .iter()
        .filter(|m| m.kind == MoveKind::Rapid && (m.to.z - safe()).abs() < 1e-9)
        .count();
    assert!(lifts >= 8, "lifted at each corner: {lifts}");
}

#[test]
fn overcut_runs_past_every_sharp_corner() {
    let t = cut(vec![square(0.0, 0.0, 10.0)], &knife(SharpCorners::Overcut));
    let points = cutting(&t);
    for past in [
        Point::new(10.5, 0.0),
        Point::new(10.0, -0.5),
        Point::new(10.0, 10.5),
        Point::new(-0.5, 10.0),
    ] {
        assert!(points.iter().any(|p| p.distance(past) < 1e-9), "{past}");
    }
}

#[test]
fn a_loop_turns_through_the_waste_without_lifting() {
    let t = cut(vec![square(0.0, 0.0, 10.0)], &knife(SharpCorners::Loop));
    let rapids = t.moves.iter().filter(|m| m.kind == MoveKind::Rapid).count();
    assert_eq!(rapids, 2, "down once and up once");
    let inside = |p: &Point| p.x > 1e-6 && p.x < 10.0 - 1e-6 && p.y > 1e-6 && p.y < 10.0 - 1e-6;
    assert!(
        !cutting(&t).iter().any(inside),
        "never into the piece: {:?}",
        cutting(&t).into_iter().filter(inside).collect::<Vec<_>>()
    );
    // each left turn of 90° looped the other way round, 270°
    let turned = t.knife.last().unwrap() - t.knife.first().unwrap();
    assert!((turned + 4.0 * 270.0).abs() < 1e-6, "{turned}");
}

#[test]
fn a_loop_into_the_piece_undercuts_and_one_with_no_room_overcuts() {
    // a hole: its waste is inside it, so a loop outside its corners would cut the piece, and
    // so would an overcut: it stops short instead
    let p = knife(SharpCorners::Loop);
    let t = cut_in(vec![square(0.0, 0.0, 40.0), square(10.0, 10.0, 10.0)], &p);
    let hole_corner = Point::new(20.0, 10.0);
    let nearest = cutting(&t)
        .iter()
        .map(|q| q.distance(hole_corner))
        .fold(f64::INFINITY, f64::min);
    assert!(
        (nearest - 0.5).abs() < 1e-9,
        "the hole's corner undercut: {nearest}"
    );
    // a line close by the corner leaves no room for the loop
    let wall = Path::polyline(&[Point::new(10.6, -5.0), Point::new(10.6, 15.0)], false);
    let t = cut_in(vec![square(0.0, 0.0, 10.0), wall], &p);
    // (the line is selected too, so it is cut along x = 10.6 itself)
    let off_the_line = |q: &&Point| (q.x - 10.6).abs() > 1e-9;
    assert!(
        cutting(&t)
            .iter()
            .filter(off_the_line)
            .all(|q| q.x < 10.6 - 0.25 + 1e-9),
        "never into the line"
    );
    assert!(
        cutting(&t)
            .iter()
            .any(|q| q.distance(Point::new(10.35, 0.0)) < 1e-9),
        "overcut up to 0.25 short of it"
    );
}

#[test]
fn round_turns_each_sharp_corner_on_a_small_radius() {
    let p = Params {
        corner_radius: 1.0,
        ..knife(SharpCorners::Round)
    };
    let t = cut(vec![square(0.0, 0.0, 10.0)], &p);
    let rapids = t.moves.iter().filter(|m| m.kind == MoveKind::Rapid).count();
    assert_eq!(rapids, 2, "down once and up once");
    for corner in corners() {
        let nearest = cutting(&t)
            .iter()
            .map(|q| q.distance(corner))
            .fold(f64::INFINITY, f64::min);
        // a 1 mm radius at a square corner passes 0.414 mm inside it
        assert!(
            (nearest - (2f64.sqrt() - 1.0)).abs() < 0.02,
            "{corner}: {nearest}"
        );
    }
}

#[test]
fn a_knife_axis_toolpath_needs_no_blade_offset_or_swivel_pressure() {
    let p = Params {
        blade_offset: 0.0,
        swivel_pressure: 90.0,
        ..knife(SharpCorners::Undercut)
    };
    assert!(made_toolpath::<DragKnifeToolpath>(vec![square(0.0, 0.0, 10.0)], &p).is_ok());
}

/// The G-code a Knife C post writes for `t`.
fn g_code(t: Toolpath) -> Vec<String> {
    use powerwhittle_post::{BUILT_IN, BitNumbers, File, Post};
    let text = BUILT_IN
        .iter()
        .find(|(file, _)| *file == "grblhal_knife_c_straight_mm.pp")
        .unwrap()
        .1;
    let post = Post::parse(text)
        .unwrap()
        .with_knife(powerwhittle_core::knife_axis::KnifeAxis::default());
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(t);
    doc.apply(&c.finish()).unwrap();
    let made = chrono::NaiveDate::from_ymd_opt(2026, 12, 16)
        .and_then(|d| d.and_hms_opt(9, 0, 0))
        .unwrap();
    let file = File {
        path: std::path::Path::new("/jobs/knife.nc"),
        job: None,
        made,
        numbers: &BitNumbers::of_job(&doc, &[], false),
        notes: &[],
    };
    post.render(&doc, &file)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A word's value on a line, as `X12.000`.
fn word(line: &str, letter: char) -> Option<f64> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(letter)?.parse().ok())
}

#[test]
fn the_g_code_never_turns_c_standing_still_below_the_safe_height() {
    let safe = safe();
    for corners in [
        SharpCorners::Undercut,
        SharpCorners::Overcut,
        SharpCorners::Loop,
        SharpCorners::Round,
    ] {
        let shapes = vec![star(), square(30.0, 0.0, 10.0), tiny_kink()];
        let lines = g_code(cut(shapes, &knife(corners)));
        let (mut at_x, mut at_y, mut at_z, mut at_c) = (None, None, None, None);
        let mut seen_c = false;
        for line in lines
            .iter()
            .filter(|l| l.starts_with("G0") || l.starts_with("G1"))
        {
            let (nx, ny, nz, nc) = (
                word(line, 'X').or(at_x),
                word(line, 'Y').or(at_y),
                word(line, 'Z').or(at_z),
                word(line, 'C').or(at_c),
            );
            seen_c |= word(line, 'C').is_some();
            let turned = matches!((at_c, nc), (Some(a), Some(b)) if a != b);
            let still = nx == at_x && ny == at_y;
            let high = at_z.is_some_and(|z: f64| z >= safe - 1e-6)
                && nz.is_some_and(|z: f64| z >= safe - 1e-6);
            assert!(
                !(turned && still && !high),
                "{corners:?}: C turns standing still in the material at {line}"
            );
            (at_x, at_y, at_z, at_c) = (nx, ny, nz, nc);
        }
        assert!(seen_c, "{corners:?}: C written");
    }
}

#[test]
fn the_preview_never_turns_the_blade_standing_still_in_the_material() {
    use powerwhittle_core::playback::Playback;
    use powerwhittle_core::simulation::Material;
    let job = powerwhittle_core::document::Job::default();
    let safe = safe();
    for corners in [
        SharpCorners::Undercut,
        SharpCorners::Overcut,
        SharpCorners::Loop,
        SharpCorners::Round,
    ] {
        let t = cut(vec![star(), square(0.0, 0.0, 10.0)], &knife(corners));
        let mut p = Playback::new(Material::new(&job, 50), &[&t], 1000.0);
        let (mut was, mut facing) = (None::<DVec3>, None::<f64>);
        // a sample every hundredth of a second: a lift out takes many
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a test's count"
        )]
        let steps = (p.length() / 0.01) as u32;
        for i in 0..=steps {
            p.seek(p.length() * f64::from(i) / f64::from(steps));
            let (tip, _) = p.tool().unwrap();
            let blade = p.blade().expect("a knife axis toolpath has a blade");
            if let (Some(w), Some(f)) = (was, facing) {
                let across = w.truncate().distance(tip.truncate());
                // a sample either side of a lift out may see a turn made at the top
                let up = w.z >= safe - 1e-9 || tip.z >= safe - 1e-9;
                assert!(
                    up || (blade - f).abs() <= MOST_TURN_PER_MM * across + 1e-6,
                    "{corners:?}: the drawn blade turns {}° standing still at {tip}",
                    blade - f
                );
            }
            (was, facing) = (Some(tip), Some(blade));
        }
    }
}
