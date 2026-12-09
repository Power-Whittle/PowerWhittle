//! The geometry of spans that snapping and the constraints that keep snapped points both
//! need: where spans cross, touch or meet square on, their quarter points and middles.

use super::SnapKind;
use crate::document::{Document, EntityId};
use crate::geometry::{Point, Segment};

/// Each shown vector's spans: its id, the span's number, where the span starts, and the
/// span.
pub(super) fn shown_spans(
    doc: &Document,
) -> impl Iterator<Item = (EntityId, usize, Point, Segment)> + '_ {
    doc.vectors
        .iter()
        .filter(|(id, _)| doc.shown(**id))
        .flat_map(|(&id, path)| {
            let starts = std::iter::once(path.start).chain(path.segments.iter().map(Segment::end));
            path.segments
                .iter()
                .zip(starts)
                .enumerate()
                .map(move |(k, (s, start))| (id, k, start, *s))
        })
}

/// The shown spans whose box comes within `reach` of `at`.
pub(super) fn spans_near(
    doc: &Document,
    at: Point,
    reach: f64,
) -> Vec<(EntityId, usize, Point, Segment)> {
    let pad = glam::DVec2::splat(reach);
    shown_spans(doc)
        .filter(|(_, _, start, span)| {
            let b = span.bounds(*start);
            crate::geometry::Rect::new(b.min - pad, b.max + pad).contains(at)
        })
        .collect()
}

/// The sine of the shallowest angle at which a curve counts as crossing another span
/// (about 0.6°). Shallower, they run along each other there, as a curve drawn twice does,
/// or one cut from another, or a Bézier copy of an arc.
const SHALLOWEST_CROSSING: f64 = 0.01;

/// Where span `a` (starting at `sa`) crosses span `b` (starting at `sb`): worked out exactly
/// for lines and arcs. A curve crosses where its chords cross the other span's, at an
/// angle: where the two run along each other they lie on one another, which is no one
/// point, and a curve that only touches another isn't counted either.
pub(crate) fn span_crossings(sa: Point, a: Segment, sb: Point, b: Segment) -> Vec<Point> {
    use Segment::{Arc, Line};
    match (a, b) {
        (Line { to: ea }, Line { to: eb }) => {
            chords_cross([sa, ea], [sb, eb]).into_iter().collect()
        }
        (Line { to }, Arc { .. }) => line_arc([sa, to], sb, b),
        (Arc { .. }, Line { to }) => line_arc([sb, to], sa, a),
        (Arc { center: c1, .. }, Arc { center: c2, .. }) => {
            let (r1, r2) = (sa.distance(c1), sb.distance(c2));
            let apart = c2 - c1;
            let gap = apart.length();
            if gap < 1e-12 || gap > r1 + r2 || gap < (r1 - r2).abs() {
                return vec![];
            }
            let along = (r1 * r1 - r2 * r2 + gap * gap) / (2.0 * gap);
            let half = (r1 * r1 - along * along).max(0.0).sqrt();
            let (way, mid) = (apart / gap, c1 + apart / gap * along);
            [mid + way.perp() * half, mid - way.perp() * half]
                .into_iter()
                .filter(|p| on_arc(sa, a, *p) && on_arc(sb, b, *p))
                .collect()
        }
        // ponytail: a curve is cut into chords a ten-thousandth of a mm off it
        _ => {
            let chords = |start, span| {
                crate::geometry::Path {
                    start,
                    segments: vec![span],
                    closed: false,
                }
                .flatten(1e-4)
            };
            let (pa, pb) = (chords(sa, a), chords(sb, b));
            let mut out = vec![];
            for x in pa.windows(2) {
                for y in pb.windows(2) {
                    out.extend(chords_cross([x[0], x[1]], [y[0], y[1]]));
                }
            }
            out.retain(|p| {
                let (da, db) = (heading_at(sa, a, *p), heading_at(sb, b, *p));
                // a curve with no heading here (a cusp) can't be told apart: kept
                da.zip(db)
                    .is_none_or(|(da, db)| da.perp_dot(db).abs() > SHALLOWEST_CROSSING)
            });
            out
        }
    }
}

/// The way `span` (starting at `start`) heads at its point nearest `p`, as a unit
/// direction; `None` where it has no length to head along.
fn heading_at(start: Point, span: Segment, p: Point) -> Option<Point> {
    match span {
        Segment::Line { to } => to - start,
        Segment::Arc { center, .. } => (p - center).perp(),
        Segment::Cubic { c1, c2, to } => cubic_dir([start, c1, c2, to], span_param(start, span, p)),
    }
    .try_normalize()
}

/// Whether `p`, on the circle of arc `span` (starting at `start`), lies within its sweep.
fn on_arc(start: Point, span: Segment, p: Point) -> bool {
    use crate::geometry::{angle, in_sweep};
    let Segment::Arc { center, ccw, to } = span else {
        return true;
    };
    in_sweep(
        angle(start - center),
        angle(to - center),
        ccw,
        angle(p - center),
    )
}

/// Where the line from `l0` to `l1` crosses arc `span` (starting at `start`).
fn line_arc([l0, l1]: [Point; 2], start: Point, span: Segment) -> Vec<Point> {
    let Segment::Arc { center, .. } = span else {
        return vec![];
    };
    // where |l0 + run·t − centre| = radius: a quadratic in t
    let (run, off, radius) = (l1 - l0, l0 - center, start.distance(center));
    let (qa, qb, qc) = (
        run.dot(run),
        2.0 * off.dot(run),
        off.dot(off) - radius * radius,
    );
    let disc = qb * qb - 4.0 * qa * qc;
    if qa < 1e-18 || disc < 0.0 {
        return vec![];
    }
    let root = disc.sqrt();
    [(-qb - root) / (2.0 * qa), (-qb + root) / (2.0 * qa)]
        .into_iter()
        .filter(|t| (0.0..=1.0).contains(t))
        .map(|t| l0 + run * t)
        .filter(|p| on_arc(start, span, *p))
        .collect()
}

/// The point `t` of the way along `span` (starting at `start`): by length along a line,
/// by angle round an arc, by its own parameter along a curve.
pub(crate) fn span_at(start: Point, span: Segment, t: f64) -> Point {
    match span {
        Segment::Line { to } => start.lerp(to, t),
        Segment::Arc { to, center, ccw } => {
            let sweep = crate::geometry::arc_sweep(start, to, center, ccw);
            center + (start - center).rotate(glam::DVec2::from_angle(sweep * t))
        }
        Segment::Cubic { c1, c2, to } => cubic_at([start, c1, c2, to], t),
    }
}

/// How far along `span` (starting at `start`) its point nearest `p` is, as [`span_at`]
/// counts it.
pub(crate) fn span_param(start: Point, span: Segment, p: Point) -> f64 {
    match span {
        Segment::Line { to } => {
            let d = to - start;
            if d.length_squared() < 1e-18 {
                return 0.0;
            }
            ((p - start).dot(d) / d.length_squared()).clamp(0.0, 1.0)
        }
        Segment::Arc { to, center, ccw } => {
            use crate::geometry::{angle, arc_sweep};
            let sweep = arc_sweep(start, to, center, ccw);
            let turned = angle(p - center) - angle(start - center);
            let turned = if ccw {
                turned.rem_euclid(std::f64::consts::TAU)
            } else {
                -(-turned).rem_euclid(std::f64::consts::TAU)
            };
            if sweep.abs() < 1e-12 {
                0.0
            } else {
                (turned / sweep).clamp(0.0, 1.0)
            }
        }
        Segment::Cubic { .. } => {
            // ponytail: the nearest of 64 samples, closed in on by thirds
            const SAMPLES: u32 = 64;
            let gap = |t: f64| span_at(start, span, t).distance(p);
            let best = (0..=SAMPLES)
                .map(|i| f64::from(i) / f64::from(SAMPLES))
                .min_by(|a, b| gap(*a).total_cmp(&gap(*b)))
                .unwrap_or(0.0);
            let step = 1.0 / f64::from(SAMPLES);
            let (mut lo, mut hi) = ((best - step).max(0.0), (best + step).min(1.0));
            for _ in 0..60 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if gap(m1) < gap(m2) {
                    hi = m2;
                } else {
                    lo = m1;
                }
            }
            f64::midpoint(lo, hi)
        }
    }
}

/// The way `span` (starting at `start`) heads on past its end (`at_end`) or back past its
/// start, as a unit direction; `None` for a span with no length there.
pub(crate) fn heading_past(start: Point, span: Segment, at_end: bool) -> Option<Point> {
    let to = span.end();
    let (out_dir, in_dir) = match span {
        Segment::Line { .. } => (to - start, to - start),
        Segment::Cubic { c1, c2, .. } => (c1 - start, to - c2),
        Segment::Arc { center, ccw, .. } => {
            let turn = |r: Point| if ccw { r.perp() } else { -r.perp() };
            (turn(start - center), turn(to - center))
        }
    };
    if at_end { in_dir } else { -out_dir }.try_normalize()
}

/// Where the chords `a` and `b` cross, if they do.
pub(super) fn chords_cross([a0, a1]: [Point; 2], [b0, b1]: [Point; 2]) -> Option<Point> {
    let (da, db) = (a1 - a0, b1 - b0);
    let denom = da.perp_dot(db);
    if denom.abs() < 1e-18 {
        return None;
    }
    let t = (b0 - a0).perp_dot(db) / denom;
    let u = (b0 - a0).perp_dot(da) / denom;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then(|| a0 + da * t)
}

/// An arc span's points at 0°, 90°, 180° and 270° round its centre that lie on it,
/// numbered by quarter turn (0 right, 1 top, 2 left, 3 bottom); none for other spans.
pub(crate) fn quadrants(from: Point, span: Segment) -> Vec<(u8, Point)> {
    use crate::geometry::{angle, in_sweep};
    let Segment::Arc { center, ccw, to } = span else {
        return vec![];
    };
    let r = from.distance(center);
    let (a0, a1) = (angle(from - center), angle(to - center));
    (0..4u8)
        .map(|q| (q, f64::from(q) * std::f64::consts::FRAC_PI_2))
        .filter(|&(_, a)| in_sweep(a0, a1, ccw, a))
        .map(|(q, a)| (q, center + glam::DVec2::from_angle(a) * r))
        .collect()
}

/// The material's corners and centre, in the order [`Anchor::Material`] numbers them.
pub(crate) fn material_points(a: crate::geometry::Rect) -> [Point; 5] {
    [
        a.min,
        a.max,
        Point::new(a.min.x, a.max.y),
        Point::new(a.max.x, a.min.y),
        a.center(),
    ]
}

/// Halfway along `span`, which starts at `from`.
pub(crate) fn span_mid(from: Point, span: Segment) -> Point {
    let to = span.end();
    match span {
        Segment::Arc { center, ccw, .. } => {
            let half = crate::geometry::arc_sweep(from, to, center, ccw) / 2.0;
            center + (from - center).rotate(glam::DVec2::from_angle(half))
        }
        Segment::Cubic { c1, c2, .. } => (from + 3.0 * c1 + 3.0 * c2 + to) / 8.0,
        Segment::Line { .. } => from.lerp(to, 0.5),
    }
}

/// Where a line from `from` meets `span` (starting at `start`) at a right angle
/// ([`SnapKind::Perpendicular`]) or just touches it ([`SnapKind::Tangent`]).
pub(crate) fn touch_and_square(start: Point, span: Segment, from: Point) -> Vec<(Point, SnapKind)> {
    use crate::geometry::{angle, in_sweep};
    let (square, touch) = (SnapKind::Perpendicular, SnapKind::Tangent);
    let end = span.end();
    let mut out = Vec::new();
    match span {
        Segment::Line { .. } => {
            let d = end - start;
            if d.length_squared() > 1e-18 {
                let t = (from - start).dot(d) / d.length_squared();
                if (0.0..=1.0).contains(&t) {
                    out.push((start + d * t, square));
                }
            }
        }
        Segment::Arc { center, ccw, .. } => {
            let (r, v) = ((start - center).length(), from - center);
            let dist = v.length();
            if dist > 1e-9 {
                let u = v / dist;
                // square on: the nearest and farthest points; touching: the two tangent
                // points, when `from` is outside the circle
                let mut on = vec![(center + u * r, square), (center - u * r, square)];
                if dist > r {
                    let turn = (r / dist).acos();
                    for t in [turn, -turn] {
                        on.push((center + u.rotate(glam::DVec2::from_angle(t)) * r, touch));
                    }
                }
                let (a0, a1) = (angle(start - center), angle(end - center));
                out.extend(
                    on.into_iter()
                        .filter(|q| in_sweep(a0, a1, ccw, angle(q.0 - center))),
                );
            }
        }
        Segment::Cubic { c1, c2, .. } => {
            let b = [start, c1, c2, end];
            let (at, dir) = (|t| cubic_at(b, t), |t| cubic_dir(b, t));
            // touching: the line from `from` runs along the curve; square on: it crosses
            // the curve's direction at a right angle
            let along = |t: f64| (at(t) - from).perp_dot(dir(t));
            let across = |t: f64| (at(t) - from).dot(dir(t));
            out.extend(roots(along).into_iter().map(|t| (at(t), touch)));
            out.extend(roots(across).into_iter().map(|t| (at(t), square)));
        }
    }
    out
}

/// A cubic Bézier's point at `t`.
fn cubic_at([p0, p1, p2, p3]: [Point; 4], t: f64) -> Point {
    let u = 1.0 - t;
    p0 * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + p3 * (t * t * t)
}

/// A cubic Bézier's direction (its derivative) at `t`.
fn cubic_dir([p0, p1, p2, p3]: [Point; 4], t: f64) -> Point {
    let u = 1.0 - t;
    (p1 - p0) * (3.0 * u * u) + (p2 - p1) * (6.0 * u * t) + (p3 - p2) * (3.0 * t * t)
}

/// Where `f` crosses zero on 0..=1: a sign change between samples, closed in on by halving.
fn roots(f: impl Fn(f64) -> f64) -> Vec<f64> {
    const SAMPLES: u32 = 64;
    const HALVINGS: u32 = 50;
    let mut out = Vec::new();
    let mut prev = (0.0, f(0.0));
    for i in 1..=SAMPLES {
        let t = f64::from(i) / f64::from(SAMPLES);
        let ft = f(t);
        if prev.1 == 0.0 {
            out.push(prev.0);
        } else if prev.1.signum() != ft.signum() && ft != 0.0 {
            let (mut lo, mut hi, mut f_lo) = (prev.0, t, prev.1);
            for _ in 0..HALVINGS {
                let mid = f64::midpoint(lo, hi);
                let fm = f(mid);
                if fm.signum() == f_lo.signum() {
                    (lo, f_lo) = (mid, fm);
                } else {
                    hi = mid;
                }
            }
            out.push(f64::midpoint(lo, hi));
        }
        prev = (t, ft);
    }
    if prev.1 == 0.0 {
        out.push(prev.0);
    }
    out
}
