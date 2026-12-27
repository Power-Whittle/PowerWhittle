//! Drag Knife with the blade turned by the machine's knife axis (C): the tip follows the
//! vectors exactly, and each move carries the way the blade faces at its end
//! ([`Toolpath::knife`](powerwhittle_core::toolpath::Toolpath::knife)).
//!
//! The one rule above all: the blade never turns standing still in the material. Gentle bends
//! and curves turn it while it moves (starting [`BLEND`] before the bend and finishing after);
//! sharp corners lift it out to turn in the air, loop through the waste, or are rounded, as
//! [`SharpCorners`] says. Headings are degrees counterclockwise from +X, counted on past a whole
//! turn, each turn the short way round.

use super::{DragKnifeToolpath, Params, SharpCorners, room};
use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point, inside};
use powerwhittle_core::knife_axis::nearest;
use powerwhittle_core::toolpath::{Move, MoveKind, cut_points, made_by, project_carrying};
use powerwhittle_core::{Change, CommandError};

/// How far before and after a gentle bend the blade turns, at most, mm (half a span at most,
/// so curves made of short spans turn smoothly all along).
const BLEND: f64 = 1.0;

/// The fastest the blade turns in the material, degrees per millimeter it moves: a bend that
/// would turn it faster is a sharp corner, however gentle its angle (90° over less than 0.9 mm
/// is as good as turning standing still).
pub(crate) const MOST_TURN_PER_MM: f64 = 100.0;

/// Spans shorter than this, mm, are merged into their neighbors before the bends are judged:
/// traced and imported vectors are full of them, and a sharp corner split over several tiny
/// spans must still count as one.
const SHORTEST_SPAN: f64 = 0.05;

/// Degrees per straight move round a loop or a rounded corner, at most.
const ARC_STEP: f64 = 5.0;

/// What became of a loop at a sharp corner.
enum Looped {
    /// Its path, from on past the corner round to behind it on the next edge.
    Round(Vec<Point>),
    /// No room: it would come within the overshoot gap of a vector, or the corner is too
    /// tight. Lifted and overcut instead.
    NoRoom,
    /// It would cut into the piece (inside a closed vector). Stopped short instead.
    IntoPiece,
}

/// What a pass needs besides the settings.
pub(crate) struct Knife<'a> {
    /// How deep this pass cuts (negative z).
    pub cut: f64,
    /// The safe height to lift out to.
    pub safe: f64,
    /// Every span of every vector, for overshoots and loops to stop short of.
    pub spans: &'a [(Point, Point)],
    /// Every closed vector: inside them is the piece (even-odd), outside is waste.
    pub rings: &'a [Vec<Point>],
}

/// The moves made so far and the heading at the end of each.
#[derive(Default)]
pub(crate) struct Cut {
    pub moves: Vec<Move>,
    pub headings: Vec<f64>,
}

impl Cut {
    fn push(&mut self, kind: MoveKind, to: Point, z: f64, heading: f64) {
        self.moves.push(Move {
            kind,
            to: to.extend(z),
        });
        self.headings.push(heading);
    }

    /// `heading` as the equivalent nearest the last one, so the blade turns the short way.
    fn near(&self, heading: f64) -> f64 {
        self.headings
            .last()
            .map_or(heading, |&last| nearest(heading, last))
    }
}

/// The heading of `dir`, degrees.
fn heading(dir: Point) -> f64 {
    dir.y.atan2(dir.x).to_degrees()
}

/// The unit direction from `a` to `b`.
fn dir(a: Point, b: Point) -> Point {
    (b - a).normalize()
}

/// The quarter turn counterclockwise of `d`.
fn left(d: Point) -> Point {
    Point::new(-d.y, d.x)
}

/// `around` turned about `centre` by `angle` radians.
fn turned(centre: Point, around: Point, angle: f64) -> Point {
    centre + Point::from_angle(angle).rotate(around - centre)
}

/// Points from `from` round `centre` by `sweep` radians, in steps of `step` radians at most,
/// `from` itself left out.
fn arc(centre: Point, from: Point, sweep: f64, step: f64) -> impl Iterator<Item = Point> {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few steps"
    )]
    let steps = (sweep.abs() / step).ceil().max(1.0) as u32;
    (1..=steps).map(move |i| turned(centre, from, sweep * f64::from(i) / f64::from(steps)))
}

impl Params {
    /// The arc step for loops and rounded corners, radians: under the sharp corner angle, so
    /// their own bends are never sharp.
    fn arc_step(&self) -> f64 {
        ARC_STEP.min(self.sharp_angle * 0.5).max(0.5).to_radians()
    }

    /// One pass along `points` with the knife axis, added to `out`. A closed shape starts and
    /// finishes halfway along its longest span (never at a corner), running on a little to
    /// close the cut.
    pub(crate) fn knife_pass(&self, points: &[Point], closed: bool, k: &Knife, out: &mut Cut) {
        let mut ring = ordered(points, closed);
        if self.sharp_corners == SharpCorners::Round {
            ring = self.rounded(&ring);
        }
        let ring = merged(&ring);
        if ring.len() < 2 {
            return;
        }
        let sharp = self.sharp_angle.to_radians();
        let over = self.overshoot.max(0.0);
        let mut runs = vec![];
        let mut run = vec![ring[0]];
        for i in 1..ring.len() - 1 {
            let (back, v, ahead) = (ring[i - 1], ring[i], ring[i + 1]);
            let (dir_in, dir_out) = (dir(back, v), dir(v, ahead));
            let turn = dir_in.angle_to(dir_out);
            if turn.abs() <= sharp && turns_moving(back, v, ahead, turn) {
                run.push(v);
                continue;
            }
            let undercut = |run: &mut Vec<Point>, runs: &mut Vec<Vec<Point>>| {
                let short_in = over.min(0.45 * back.distance(v));
                let short_out = over.min(0.45 * v.distance(ahead));
                run.push(v - short_in * dir_in);
                runs.push(std::mem::take(run));
                run.push(v + short_out * dir_out);
            };
            let lifted_over = |run: &mut Vec<Point>, runs: &mut Vec<Vec<Point>>| {
                run.push(v + room(k.spans, v, dir_in, over) * dir_in);
                runs.push(std::mem::take(run));
                run.extend([v - room(k.spans, v, -dir_out, over) * dir_out, v]);
            };
            match self.sharp_corners {
                SharpCorners::Overcut => lifted_over(&mut run, &mut runs),
                SharpCorners::Loop => match self.loop_at(v, dir_in, dir_out, turn, k) {
                    Looped::Round(path) => {
                        run.push(v);
                        run.extend(path);
                        run.push(v);
                    }
                    Looped::NoRoom => lifted_over(&mut run, &mut runs),
                    // an overcut there would slit the piece too: stop short instead
                    Looped::IntoPiece => undercut(&mut run, &mut runs),
                },
                // Undercut, and a corner rounding could not take
                SharpCorners::Undercut | SharpCorners::Round => undercut(&mut run, &mut runs),
            }
        }
        let end = ring[ring.len() - 1];
        run.push(end);
        if closed {
            // on past the start along the first span, to close the cut
            let first = ring[1] - ring[0];
            run.push(end + over.min(0.5 * first.length()) * first.normalize());
        }
        runs.push(run);
        for mut run in runs {
            run.dedup_by(|a, b| a.distance(*b) < 1e-9);
            if run.len() > 1 {
                cut_run(&run, k, out);
            }
        }
    }

    /// A loop through the waste at the sharp corner `v` (turning `turn` radians from `dir_in` to
    /// `dir_out`): on past the corner, round a circle of the corner radius turning the other way,
    /// and back onto the next edge behind the corner; or why not ([`Looped`]).
    fn loop_at(&self, v: Point, dir_in: Point, dir_out: Point, turn: f64, k: &Knife) -> Looped {
        let r = self.corner_radius;
        let opening = std::f64::consts::PI - turn.abs();
        // round a loop of steps this small the blade would turn too fast to count as moving
        // (its steps turn one radian per radius of travel: 57.3° per mm on a 1 mm loop)
        let step_turn = 1f64.to_degrees();
        if r <= 0.0 || opening < 1e-3 || step_turn / r > MOST_TURN_PER_MM {
            return Looped::NoRoom;
        }
        let along = r / (opening / 2.0).tan();
        if along > 10.0 * r {
            return Looped::NoRoom;
        }
        let (p1, p2) = (v + along * dir_in, v - along * dir_out);
        let side = -turn.signum();
        let centre = p1 + side * r * left(dir_in);
        if inside(k.rings, centre) {
            return Looped::IntoPiece;
        }
        let sweep = side * (std::f64::consts::TAU - turn.abs());
        let mut path = vec![p1];
        path.extend(arc(centre, p1, sweep, self.arc_step()));
        if let Some(last) = path.last_mut() {
            *last = p2;
        }
        // clear of every vector: out along the edge, round the loop, back along the next edge
        let clear = |a: Point, b: Point| {
            let length = a.distance(b);
            length < 1e-9 || room(k.spans, a, dir(a, b), length) >= length - 1e-9
        };
        let round_clear = path.windows(2).all(|w| clear(w[0], w[1]));
        if clear(v, p1) && round_clear && clear(v, p2) {
            Looped::Round(path)
        } else {
            Looped::NoRoom
        }
    }

    /// `ring` with each sharp corner rounded off with the corner radius (smaller where its
    /// spans are short).
    fn rounded(&self, ring: &[Point]) -> Vec<Point> {
        let sharp = self.sharp_angle.to_radians();
        let mut out = vec![ring[0]];
        for i in 1..ring.len() - 1 {
            let (v, ahead) = (ring[i], ring[i + 1]);
            let back = *out.last().expect("started");
            let (dir_in, dir_out) = (dir(back, v), dir(v, ahead));
            let turn = dir_in.angle_to(dir_out);
            let half = (turn.abs() / 2.0).tan();
            if turn.abs() <= sharp || self.corner_radius <= 0.0 || !half.is_finite() {
                out.push(v);
                continue;
            }
            let set_back = (self.corner_radius * half)
                .min(back.distance(v))
                .min(0.5 * v.distance(ahead));
            let radius = set_back / half;
            let start = v - set_back * dir_in;
            let centre = start + turn.signum() * radius * left(dir_in);
            out.push(start);
            out.extend(arc(centre, start, turn, self.arc_step()));
            if let Some(last) = out.last_mut() {
                *last = v + set_back * dir_out;
            }
        }
        out.push(ring[ring.len() - 1]);
        out
    }
}

/// `points` in the order cut: as they are when open; when closed, from halfway along the
/// longest span, round, and back to there.
fn ordered(points: &[Point], closed: bool) -> Vec<Point> {
    if !closed {
        return points.to_vec();
    }
    let n = points.len();
    let longest = (0..n)
        .max_by(|&a, &b| {
            let span = |i: usize| points[i].distance(points[(i + 1) % n]);
            span(a).total_cmp(&span(b))
        })
        .expect("points");
    let middle = points[longest].midpoint(points[(longest + 1) % n]);
    let mut ring = vec![middle];
    ring.extend((1..=n).map(|i| points[(longest + i) % n]));
    ring.push(middle);
    ring
}

/// One run cut without lifting: down at its start from above (the blade already turned in
/// the air), along it turning only while moving, and up at its end.
fn cut_run(run: &[Point], knife: &Knife, out: &mut Cut) {
    let mut headings: Vec<f64> = vec![];
    for w in run.windows(2) {
        let h = heading(dir(w[0], w[1]));
        let h = headings
            .last()
            .map_or_else(|| out.near(h), |&last| nearest(h, last));
        headings.push(h);
    }
    let start = run[0];
    out.push(MoveKind::Rapid, start, knife.safe, headings[0]);
    out.push(MoveKind::Plunge, start, knife.cut, headings[0]);
    let spans = headings.len();
    for (i, w) in run.windows(2).enumerate() {
        let (from, to) = (w[0], w[1]);
        let length = from.distance(to);
        let d = dir(from, to);
        let h = headings[i];
        let bends = |other: Option<&f64>| other.is_some_and(|o| (o - h).abs() > 1e-9);
        let before = if i > 0 && bends(headings.get(i - 1)) {
            BLEND.min(length / 2.0)
        } else {
            0.0
        };
        let after = if i + 1 < spans && bends(headings.get(i + 1)) {
            BLEND.min(length / 2.0)
        } else {
            0.0
        };
        if before > 0.0 {
            out.push(MoveKind::Cut, from + before * d, knife.cut, h);
        }
        if length - before - after > 1e-9 {
            out.push(MoveKind::Cut, to - after * d, knife.cut, h);
        }
        if after > 0.0 {
            out.push(
                MoveKind::Cut,
                to,
                knife.cut,
                f64::midpoint(h, headings[i + 1]),
            );
        }
    }
    let end = run[run.len() - 1];
    let last = *out.headings.last().expect("cut");
    out.push(MoveKind::Rapid, end, knife.safe, last);
}

/// `ring` with spans shorter than [`SHORTEST_SPAN`] merged away, its first and last points
/// kept.
fn merged(ring: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = vec![ring[0]];
    for &p in &ring[1..] {
        if out[out.len() - 1].distance(p) >= SHORTEST_SPAN {
            out.push(p);
        }
    }
    let last = ring[ring.len() - 1];
    if out[out.len() - 1] != last {
        if out.len() > 1 {
            out.pop();
        }
        out.push(last);
    }
    out
}

/// Whether the bend at `v` (from `back`, on to `ahead`, turning `turn` radians) turns the
/// blade slowly enough while it moves: over the stretch either side that
/// [`cut_run`] turns it on, no faster than [`MOST_TURN_PER_MM`].
fn turns_moving(back: Point, v: Point, ahead: Point, turn: f64) -> bool {
    let travel = BLEND.min(back.distance(v) / 2.0) + BLEND.min(v.distance(ahead) / 2.0);
    turn.abs().to_degrees() <= MOST_TURN_PER_MM * travel
}
/// The whole toolpath with the knife axis: each selected vector in its passes, each pass
/// from above (`top`, `safe`: the heights), every heading kept with its move.
pub(crate) fn run(
    doc: &Document,
    p: &Params,
    ids: Vec<EntityId>,
    paths: &[Path],
    (top, safe): (f64, f64),
    spans: &[(Point, Point)],
) -> Result<Change, CommandError> {
    let rings: Vec<Vec<Point>> = doc
        .vectors
        .values()
        .filter(|v| v.closed)
        .map(cut_points)
        .collect();
    let mut out = Cut::default();
    for path in paths {
        let mut points = cut_points(path);
        points.dedup_by(|a, b| a.distance(*b) < 1e-9);
        if path.closed && points.len() > 1 && points[0].distance(points[points.len() - 1]) < 1e-9 {
            points.pop();
        }
        if points.len() < 2 {
            continue;
        }
        for pass in 1..=p.passes {
            let k = Knife {
                cut: top - p.cut_depth() * f64::from(pass) / f64::from(p.passes),
                safe,
                spans,
                rings: &rings,
            };
            p.knife_pass(&points, path.closed, &k, &mut out);
        }
    }
    let (moves, knife) = if p.project_onto_model {
        project_carrying(doc, &p.tool, &out.moves, &out.headings)?
    } else {
        (out.moves, out.headings)
    };
    let mut toolpath = made_by::<DragKnifeToolpath>(p, p.name.clone(), p.tool.clone(), ids, moves);
    toolpath.knife = knife;
    let mut c = Change::builder(doc);
    c.add_toolpath(toolpath);
    Ok(c.finish())
}

#[cfg(test)]
mod tests;
