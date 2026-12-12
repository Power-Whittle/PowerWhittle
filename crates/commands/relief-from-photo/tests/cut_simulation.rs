//! A relief made with Relief from Photo, finished with a 3D toolpath, previews in the cut
//! simulation as the relief it was made from: no detail missing, none stepped.

use std::f64::consts::{PI, SQRT_2};

use cmd_3d_finishing_toolpath::{FinishingToolpath3d, Params as Finishing};
use cmd_relief_from_photo::{DepthFrom, Params, ReliefFromPhoto};
use powerwhittle_core::bitmap::Bitmap;
use powerwhittle_core::component::{MachiningBoundary, model, seat_in_material};
use powerwhittle_core::document::{Document, Job};
use powerwhittle_core::geometry::{Point, Rect};
use powerwhittle_core::simulation::Material;
use powerwhittle_core::toolpath::ToolDatabase;
use powerwhittle_core::{Change, Command};

/// The depth map's side, in mm and in pixels, set 5 mm in from the corner of a 40 mm job.
const SIDE: f64 = 30.0;
const PIXELS: usize = 200;
const CORNER: f64 = 5.0;
/// How high the relief stands.
const HEIGHT: f64 = 3.0;
/// Simulation cells across the 40 mm job: 0.1 mm each.
const CELLS: usize = 400;
/// Samples along each side of the picture, 0.5 mm apart.
const SAMPLES: usize = 57;
const SPACING: f64 = 0.5;

/// A smooth hill with ripples across it, 6 mm apart and about 0.3 mm high at its top: the
/// detail a missing or stepped cut would lose. 0 at the picture's edge so no wall stands
/// there, and never curved tighter than the 3 mm ball can follow.
fn rippled(u: f64, v: f64) -> f64 {
    smooth(u, v) * (0.9 + 0.1 * (2.0 * PI * 5.0 * u).sin())
}

/// [`rippled`] without its ripples.
fn smooth(u: f64, v: f64) -> f64 {
    (PI * u).sin().powi(2) * (PI * v).sin().powi(2)
}

/// A job holding the relief Relief from Photo makes from a float depth map of `depth`
/// (0 to 1 over the picture), with nothing taken from the shading or smoothed away.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel counts, and tones 0 to 1"
)]
fn relief(depth: impl Fn(f64, f64) -> f64) -> Document {
    let mut doc = Document {
        job: Job {
            width: 40.0,
            height: 40.0,
            thickness: 10.0,
            ..Job::default()
        },
        ..Document::default()
    };
    let tones: Vec<f32> = (0..PIXELS * PIXELS)
        .map(|i| {
            let centre = |n: usize| (n as f64 + 0.5) / PIXELS as f64;
            depth(centre(i % PIXELS), centre(i / PIXELS)) as f32
        })
        .collect();
    let mut c = Change::builder(&doc);
    c.add_bitmap(Bitmap {
        name: "depth map".into(),
        columns: PIXELS,
        rows: PIXELS,
        // the 8-bit greys an import keeps beside the full-precision tones
        grey: tones.iter().map(|t| (t * 255.0).round() as u8).collect(),
        rect: Rect::new(
            Point::new(CORNER, CORNER),
            Point::new(CORNER + SIDE, CORNER + SIDE),
        ),
        depth: tones,
        rgb: Vec::new(),
    });
    doc.apply(&c.finish()).unwrap();
    let params = Params {
        depth_from: DepthFrom::Picture,
        background_cut_off: 0.0,
        depth_cut_off: 0.0,
        fine_detail: 0.0,
        smoothness: 0,
        lift: 0.0,
        max_height: HEIGHT,
        ..Params::default()
    };
    doc.apply(&ReliefFromPhoto::run(&doc, &params).unwrap())
        .unwrap();
    doc
}

/// Points [`SPACING`] apart over the picture, 1 mm in from its edge, a column at a time.
#[expect(clippy::cast_precision_loss, reason = "a few dozen samples")]
fn samples() -> Vec<Point> {
    let along = || (0..SAMPLES).map(|i| CORNER + 1.0 + SPACING * i as f64);
    along()
        .flat_map(|x| along().map(move |y| Point::new(x, y)))
        .collect()
}

/// The relief's height at each sample, set in the material as the 3D toolpaths cut it.
fn heights(doc: &Document) -> Vec<f64> {
    let mut shape = model(doc, CELLS);
    seat_in_material(&doc.job, &mut shape, MachiningBoundary::Material);
    samples().iter().map(|&p| shape.at(p).unwrap()).collect()
}

/// The steepest slope (rise over run) between neighbouring samples of `heights`.
fn steepest(heights: &[f64]) -> f64 {
    let at = |x: usize, y: usize| heights[x * SAMPLES + y];
    (0..SAMPLES - 1)
        .flat_map(|x| (0..SAMPLES - 1).map(move |y| (x, y)))
        .map(|(x, y)| (at(x + 1, y) - at(x, y)).hypot(at(x, y + 1) - at(x, y)) / SPACING)
        .fold(0.0, f64::max)
}

/// The largest and the mean distance between `a` and `b`.
#[expect(clippy::cast_precision_loss, reason = "a few thousand samples")]
fn errors(a: &[f64], b: &[f64]) -> (f64, f64) {
    let gaps: Vec<f64> = a.iter().zip(b).map(|(a, b)| (a - b).abs()).collect();
    let largest = gaps.iter().copied().fold(0.0, f64::max);
    (largest, gaps.iter().sum::<f64>() / gaps.len() as f64)
}

/// How many different heights `values` hold, to the micrometre.
#[expect(clippy::cast_possible_truncation, reason = "heights of a few mm")]
fn levels(values: &[f64]) -> usize {
    let mut microns: Vec<i64> = values.iter().map(|v| (v * 1000.0).round() as i64).collect();
    microns.sort_unstable();
    microns.dedup();
    microns.len()
}

#[test]
fn a_relief_cut_with_a_ball_nose_matches_the_relief_it_was_made_from() {
    let doc = relief(rippled);
    let ball = ToolDatabase::starter()
        .get("3 mm Ball Nose")
        .unwrap()
        .clone();
    let finishing = Finishing {
        tools: vec![ball.clone()],
        ..Finishing::default()
    };
    let mut cut_doc = doc.clone();
    cut_doc
        .apply(&FinishingToolpath3d::run(&doc, &finishing).unwrap())
        .unwrap();
    let mut cut = Material::new(&doc.job, CELLS);
    cut.cut(cut_doc.toolpaths.values().next().unwrap());
    let simulated: Vec<f64> = samples().iter().map(|&p| cut.at(p).unwrap()).collect();
    let made = heights(&doc);

    // What a perfect cut still leaves, from the bit, its stepover and the grids involved:
    // - the scallop between passes, h = r - sqrt(r^2 - (s/2)^2), on the steepest slope
    //   (passes there lie s / cos apart along the surface, and h shows 1 / cos taller);
    // - the relief holds one height per model cell, so two grids reading it can land a
    //   cell apart, diagonally: slope x cell x sqrt 2;
    // - the toolpath sets the ball on model points a twentieth of its width apart (no
    //   finer than the model), and it sinks between them by up to (g / sqrt 2)^2 / 2r;
    // - the gouge accuracy the toolpath splits its moves to.
    // The simulation's own cells add nothing: it and the relief are read at the same ones.
    let r = ball.diameter / 2.0;
    let stepover = ball.finishing_stepover() * ball.diameter;
    let scallop = |s: f64| r - (r * r - (s / 2.0).powi(2)).sqrt();
    let slope = steepest(&made);
    let cos = 1.0 / slope.hypot(1.0);
    let cell = doc.job.model_cell();
    let points = (ball.diameter / 20.0).max(cell);
    let largest_allowed = scallop(stepover / cos) / cos
        + slope * cell * SQRT_2
        + points * points / (4.0 * r) / cos
        + powerwhittle_core::accuracy::get().finishing_3d;
    // over a whole pass a scallop averages a third of its height; the full height is room
    let mean_allowed = scallop(stepover);

    let (largest, mean) = errors(&simulated, &made);
    assert!(
        largest <= largest_allowed && mean <= mean_allowed,
        "the cut strays {largest:.4} mm at most (allowed {largest_allowed:.4}), \
         {mean:.4} mm on average (allowed {mean_allowed:.4})"
    );
    // more heights than an 8-bit picture has tones: neither is held to coarse levels
    for (name, surface) in [("the cut", &simulated), ("the relief", &made)] {
        let found = levels(surface);
        assert!(found > 256, "{name} has only {found} heights: stepped");
    }

    // the same comparison tells a wrong relief apart, so it cannot pass by being loose
    let raised: Vec<f64> = made.iter().map(|h| h + 2.0).collect();
    let terraced: Vec<f64> = made.iter().map(|h| (h / 0.25).round() * 0.25).collect();
    let unrippled = heights(&relief(smooth));
    for (name, wrong) in [
        ("2 mm higher", raised),
        ("in 0.25 mm terraces", terraced),
        ("without its ripples", unrippled),
    ] {
        let (largest, mean) = errors(&simulated, &wrong);
        assert!(
            largest > largest_allowed && mean > mean_allowed,
            "the cut also matches the relief {name}: {largest:.4} mm at most, {mean:.4} on \
             average"
        );
    }
}
