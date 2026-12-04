//! Snapping: points the pointer jumps to while drawing or moving nodes. Snapping
//! Options (F4) choose them: geometry (span ends and middles, arc centres, object centres),
//! the job's centre and corners, and a grid. Smart snapping lines the pointer up with those
//! points across or up and down when none is near, and puts it on the tangent of a span
//! where the span ends, or square to that tangent. A line's far end also snaps, as a CAD
//! program's object snaps do, to where the line would meet a span square on (Perpendicular)
//! or just touch a curve (Tangent). Each snap says what kind it is, so the view can mark it.

use crate::constraint::Anchor;
use crate::document::{Document, EntityId};
use crate::geometry::{Point, Segment};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the dialog's own check boxes"
)]
pub struct SnapOptions {
    pub snap_to_grid: bool,
    #[schemars(extend("x-unit" = "mm"), range(min = 0))]
    pub grid_spacing: f64,
    #[schemars(title = "Snap to job center and corners")]
    pub job_center_and_corners: bool,
    /// Snap to points on the vectors (the ones below)
    pub geometry_snapping: bool,
    /// The middle of each shape's outline box
    pub object_centers: bool,
    /// Where each line or curve starts and ends (a square marker)
    #[schemars(title = "End points")]
    pub span_end_points: bool,
    /// Halfway along each line or curve (a triangle marker)
    #[schemars(title = "Middle points")]
    pub span_mid_points: bool,
    /// The centre of each circle and arc (a plus marker)
    pub arc_centers: bool,
    /// The top, bottom, left and right of each circle and arc (a diamond marker)
    #[serde(default = "on")]
    #[schemars(title = "Quadrants")]
    pub quadrants: bool,
    /// Where two lines or curves cross (a circled X marker)
    #[serde(default = "on")]
    #[schemars(title = "Intersections")]
    pub intersections: bool,
    /// Anywhere along a line or curve, when no other point is near (an hourglass marker).
    /// Off to start with, as it makes points land a hair off where you meant
    #[serde(default)]
    pub nearest: bool,
    /// While drawing a line, where it would just touch a circle or curve without crossing
    /// it (a circle marker)
    #[serde(default = "on")]
    pub tangent: bool,
    /// While drawing a line, where it would meet a line or curve at a right angle (a
    /// right-angle marker)
    #[serde(default = "on")]
    pub perpendicular: bool,
    /// Straight on past the end of a line or curve, the way it was heading (a
    /// three-dot marker)
    #[serde(default = "on")]
    pub extension: bool,
    /// Line the pointer up with the snap points, across or up and down, when none is near
    #[serde(default = "on")]
    pub smart_snapping: bool,
    /// Keep a point drawn on a snap tied there, so it follows when what it snapped to
    /// moves. Off, a snap only places the point
    #[serde(default = "on")]
    #[schemars(title = "Auto Constrain")]
    pub auto_constrain: bool,
    /// How near, in screen pixels, the pointer must come to a point to snap to it
    #[schemars(range(min = 1, max = 50), extend("x-unit" = "px"))]
    pub snapping_radius: f64,
    /// How far Ctrl and an arrow key move the selection
    #[serde(default = "nudge")]
    #[schemars(title = "Fixed nudge distance", extend("x-unit" = "mm"), range(min = 0))]
    pub fixed_nudge: f64,
    /// The angle a rotate drag snaps to while Shift is held: a half of a half of a turn and
    /// so on down to 22.5°, or every 10° or 5° for finer work
    #[serde(default)]
    #[schemars(title = "Rotate snap angle with Shift")]
    pub rotate_step: RotateSnap,
    /// The finer angle a rotate drag snaps to while Ctrl is held
    #[serde(default = "fine_rotate_step")]
    #[schemars(
        title = "Rotate snap angle with Ctrl",
        extend("x-unit" = "°"),
        range(min = 0.1, max = 45)
    )]
    pub fine_rotate_step: f64,
}

fn nudge() -> f64 {
    1.0
}

/// The angles a rotate drag can snap to with Shift: halves of a turn down to 22.5°, then
/// every 10° or 5°.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum RotateSnap {
    /// Quarter turns
    #[serde(rename = "90")]
    #[schemars(title = "90°")]
    Ninety,
    /// Eighths of a turn
    #[serde(rename = "45")]
    #[schemars(title = "45°")]
    FortyFive,
    /// Sixteenths of a turn
    #[default]
    #[serde(rename = "22.5")]
    #[schemars(title = "22.5°")]
    TwentyTwoAndAHalf,
    /// Every 10°
    #[serde(rename = "10")]
    #[schemars(title = "10°")]
    Ten,
    /// Every 5°
    #[serde(rename = "5")]
    #[schemars(title = "5°")]
    Five,
}

impl RotateSnap {
    /// Every choice, coarsest first.
    pub const ALL: [Self; 5] = [
        Self::Ninety,
        Self::FortyFive,
        Self::TwentyTwoAndAHalf,
        Self::Ten,
        Self::Five,
    ];

    /// The angle, degrees.
    pub fn degrees(self) -> f64 {
        match self {
            Self::Ninety => 90.0,
            Self::FortyFive => 45.0,
            Self::TwentyTwoAndAHalf => 22.5,
            Self::Ten => 10.0,
            Self::Five => 5.0,
        }
    }
}

fn fine_rotate_step() -> f64 {
    crate::handles::FINE_ROTATE_STEP
}

fn on() -> bool {
    true
}

impl Default for SnapOptions {
    fn default() -> Self {
        Self {
            snap_to_grid: false,
            grid_spacing: 10.0,
            job_center_and_corners: true,
            geometry_snapping: true,
            object_centers: true,
            span_end_points: true,
            span_mid_points: true,
            arc_centers: true,
            quadrants: true,
            intersections: true,
            nearest: false,
            tangent: true,
            perpendicular: true,
            extension: true,
            smart_snapping: true,
            auto_constrain: true,
            // ponytail: the slider runs Small to Large; 8 px is our middle [inf]
            snapping_radius: 8.0,
            fixed_nudge: nudge(),
            rotate_step: RotateSnap::default(),
            fine_rotate_step: fine_rotate_step(),
        }
    }
}

/// What the pointer snapped to, for the marker the view draws and the status bar's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapKind {
    /// Where a span starts or ends
    End,
    /// Halfway along a span
    Mid,
    /// The centre of an arc or circle
    ArcCenter,
    /// The centre of a vector's bounding box
    ObjectCenter,
    /// A corner or the centre of the job
    JobPoint,
    /// Where a line from the previous point just touches a curve
    Tangent,
    /// Where a line from the previous point meets a span at a right angle
    Perpendicular,
    /// On a guide line
    Guide,
    /// The top, bottom, left or right of a circle or arc
    Quadrant,
    /// Where two spans cross
    Intersection,
    /// The point on a span nearest the pointer
    Nearest,
    /// Running on past a span's end, the way it was heading
    Extension,
    /// Lined up with a snap point, square to a span's end, or on along it back over it
    Aligned,
    /// A point of the snap grid
    Grid,
}

impl SnapKind {
    /// Every kind.
    pub const ALL: [Self; 14] = [
        Self::End,
        Self::Mid,
        Self::ArcCenter,
        Self::ObjectCenter,
        Self::JobPoint,
        Self::Tangent,
        Self::Perpendicular,
        Self::Quadrant,
        Self::Intersection,
        Self::Nearest,
        Self::Extension,
        Self::Guide,
        Self::Aligned,
        Self::Grid,
    ];

    /// A word or two for the marker's label.
    pub fn label(self) -> &'static str {
        match self {
            Self::End => "End",
            Self::Mid => "Middle",
            Self::ArcCenter => "Center",
            Self::ObjectCenter => "Shape center",
            Self::JobPoint => "Material",
            Self::Tangent => "Tangent",
            Self::Perpendicular => "Perpendicular",
            Self::Quadrant => "Quadrant",
            Self::Intersection => "Intersection",
            Self::Nearest => "Nearest",
            Self::Extension => "Extension",
            Self::Guide => "Guide",
            Self::Aligned => "Lined up",
            Self::Grid => "Grid",
        }
    }

    /// What it means, in plain words, for the status bar.
    pub fn explain(self) -> &'static str {
        match self {
            Self::End => "the end of a line or curve",
            Self::Mid => "halfway along a line or curve",
            Self::ArcCenter => "the center of a circle or arc",
            Self::ObjectCenter => "the middle of a shape's outline box",
            Self::JobPoint => "a corner or the center of the material",
            Self::Tangent => "the line just touches the curve here without crossing it",
            Self::Perpendicular => "the line meets this one at a right angle",
            Self::Quadrant => "the top, bottom, left or right of a circle or arc",
            Self::Intersection => "where two lines or curves cross",
            Self::Nearest => "the nearest point on a line or curve",
            Self::Extension => "straight on past the end of a line or curve",
            Self::Guide => "on a guide line",
            Self::Aligned => "in line with a snap point, or running on from a line's end",
            Self::Grid => "a point of the snap grid",
        }
    }
}

/// Where the pointer snapped, and to what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub at: Point,
    pub kind: SnapKind,
    /// The thing it snapped to, when a point placed there should stay on it: what a
    /// [`Constraint`](crate::constraint::Constraint) keeps it to.
    pub on: Option<Anchor>,
}

impl Snap {
    /// A snap to nothing in particular (a grid point, a guide, a lined-up point).
    pub fn free(at: Point, kind: SnapKind) -> Self {
        Self { at, kind, on: None }
    }

    /// A snap that a point placed there stays on.
    pub fn on(at: Point, kind: SnapKind, anchor: Anchor) -> Self {
        Self {
            at,
            kind,
            on: Some(anchor),
        }
    }
}

impl SnapOptions {
    /// Saved options (`saved`, as JSON) made ready to read: the one Tangent and
    /// perpendicular tick of older versions becomes the Tangent and the Perpendicular
    /// ticks, so one left off turns both off.
    pub fn upgrade(saved: &mut serde_json::Value) {
        let Some(map) = saved.as_object_mut() else {
            return;
        };
        if let Some(both) = map.remove("tangent_and_perpendicular") {
            for key in ["tangent", "perpendicular"] {
                map.entry(key).or_insert_with(|| both.clone());
            }
        }
    }

    /// The angles a rotate drag snaps to with Shift and Ctrl.
    pub fn steps(&self) -> crate::handles::Steps {
        crate::handles::Steps {
            shift: self.rotate_step.degrees(),
            fine: self.fine_rotate_step,
        }
    }

    /// Where `at` snaps to: the nearest snap point within `reach` (job mm), else the grid
    /// when it is on, else `at` itself.
    pub fn snap(&self, doc: &Document, at: Point, reach: f64) -> Point {
        self.find(doc, None, at, reach).map_or(at, |s| s.at)
    }

    /// Where the end of a line drawn from `from` snaps: as [`Self::snap`], and also to where
    /// the line would meet a span square on, or touch a curve.
    pub fn snap_from(&self, doc: &Document, from: Point, at: Point, reach: f64) -> Point {
        self.find(doc, Some(from), at, reach).map_or(at, |s| s.at)
    }

    /// What `at` snaps to, if anything: the nearest snap point within `reach` (with `from`,
    /// the start of a line being drawn, also its tangent and perpendicular points), else a
    /// guide or a line through a snap point, else the grid.
    pub fn find(&self, doc: &Document, from: Option<Point>, at: Point, reach: f64) -> Option<Snap> {
        let mut points = self.points(doc);
        if let Some(from) = from {
            points.extend(self.square_and_tangent(doc, from));
        }
        points.extend(self.crossings(doc, at, reach));
        let near = points
            .into_iter()
            .map(|s| (s, s.at.distance(at)))
            .filter(|(_, d)| *d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((s, _)) = near {
            return Some(s);
        }
        if let Some(s) = self.nearest_on(doc, at, reach) {
            return Some(s);
        }
        if let Some(s) = self.lined(doc, at, reach) {
            return Some(s);
        }
        (self.snap_to_grid && self.grid_spacing > 0.0).then(|| {
            let g = self.grid_spacing;
            let origin = doc.job.area().min;
            Snap::free(origin + ((at - origin) / g).round() * g, SnapKind::Grid)
        })
    }

    /// Where spans cross near `at` (Intersection). A crossing at a span's end is that
    /// end's own snap.
    fn crossings(&self, doc: &Document, at: Point, reach: f64) -> Vec<Snap> {
        if !(self.geometry_snapping && self.intersections) {
            return vec![];
        }
        let chords = chords_near(doc, at, reach);
        let mut out = vec![];
        for (k, a) in chords.iter().enumerate() {
            for b in &chords[k + 1..] {
                if a.0 == b.0 {
                    continue;
                }
                let Some(p) = chords_cross(a.1, b.1) else {
                    continue;
                };
                let at_an_end = a.2.iter().chain(&b.2).any(|e| e.distance(p) <= 1e-6);
                if !at_an_end {
                    out.push(Snap::free(p, SnapKind::Intersection));
                }
            }
        }
        // TODO(PR 2): an Anchor for a crossing, so Auto Constrain can keep a point on it
        out
    }

    /// The point on a span nearest `at`, within `reach` (Nearest).
    fn nearest_on(&self, doc: &Document, at: Point, reach: f64) -> Option<Snap> {
        if !(self.geometry_snapping && self.nearest) {
            return None;
        }
        // TODO(PR 2): an Anchor for a point along a span, so Auto Constrain can keep it there
        // the nearest point is where a line from the pointer meets the span square on, or
        // one of its ends
        shown_spans(doc)
            .flat_map(|(_, _, start, span)| {
                let feet = touch_and_square(start, span, at)
                    .into_iter()
                    .filter(|q| q.1 == SnapKind::Perpendicular)
                    .map(|q| q.0);
                feet.chain([start, span.end()])
            })
            .filter(|p| p.distance(at) <= reach)
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
            .map(|p| Snap::free(p, SnapKind::Nearest))
    }

    /// With no point near: the lines the pointer is pulled onto: guides (with geometry
    /// snapping) and, with smart snapping, lines through every snap point across and up and
    /// down, and along or square to a span where it ends.
    fn lined(&self, doc: &Document, at: Point, reach: f64) -> Option<Snap> {
        // ponytail: the smart lines go only through the nodes hovered
        let (mut xs, mut ys) = (vec![], vec![]);
        // angled guides: the point on them nearest the pointer
        let mut tilted: Vec<Snap> = vec![];
        if self.geometry_snapping {
            for g in &doc.guides {
                if g.tilted() {
                    let q = g.nearest(at);
                    if q.distance(at) <= reach {
                        tilted.push(Snap::free(q, SnapKind::Guide));
                    }
                } else {
                    if g.vertical { &mut xs } else { &mut ys }.push((g.at, SnapKind::Guide));
                }
            }
        }
        if self.smart_snapping {
            for q in self.points(doc) {
                xs.push((q.at.x, SnapKind::Aligned));
                ys.push((q.at.y, SnapKind::Aligned));
            }
        }
        let nearest = |lines: &[(f64, SnapKind)], v: f64| {
            lines
                .iter()
                .copied()
                .filter(|(l, _)| (l - v).abs() <= reach)
                .min_by(|a, b| (a.0 - v).abs().total_cmp(&(b.0 - v).abs()))
        };
        let (x, y) = (nearest(&xs, at.x), nearest(&ys, at.y));
        let lined = (x.is_some() || y.is_some()).then(|| {
            // a guide's own name wins over lining up
            let guide = [x, y].iter().flatten().any(|l| l.1 == SnapKind::Guide);
            Snap::free(
                Point::new(x.map_or(at.x, |l| l.0), y.map_or(at.y, |l| l.0)),
                if guide {
                    SnapKind::Guide
                } else {
                    SnapKind::Aligned
                },
            )
        });
        let lined = tilted
            .into_iter()
            .chain(lined)
            .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)));
        // a span's tangent where it ends, or the line square to it, when nearer
        let along = (self.smart_snapping || self.extension)
            .then(|| self.tangent_snap(doc, at, reach))
            .flatten()
            .map(|(p, kind)| Snap::free(p, kind));
        match (lined, along) {
            (Some(l), Some(t)) if t.at.distance(at) < l.at.distance(at) => Some(t),
            (Some(l), _) => Some(l),
            (None, t) => t,
        }
    }

    /// Points on the spans where a line from `from` would meet them at a right angle
    /// (Perpendicular), or just touch a curve (Tangent).
    fn square_and_tangent(&self, doc: &Document, from: Point) -> Vec<Snap> {
        let mut out = Vec::new();
        if !((self.tangent || self.perpendicular) && self.geometry_snapping) {
            return out;
        }
        for (id, path) in &doc.vectors {
            if !doc.shown(*id) {
                continue;
            }
            let mut start = path.start;
            for (k, span) in path.segments.iter().enumerate() {
                for (at, kind) in touch_and_square(start, *span, from) {
                    let wanted = if kind == SnapKind::Tangent {
                        self.tangent
                    } else {
                        self.perpendicular
                    };
                    if !wanted {
                        continue;
                    }
                    let anchor = if kind == SnapKind::Tangent {
                        Anchor::Tangent {
                            vector: *id,
                            span: k,
                        }
                    } else {
                        Anchor::Perpendicular {
                            vector: *id,
                            span: k,
                        }
                    };
                    out.push(Snap::on(at, kind, anchor));
                }
                start = span.end();
            }
        }
        out
    }

    /// The nearest point within `reach` of `at` on a line through a span's end along the
    /// span's direction there (its tangent), or square to it: running on past the end is
    /// [`SnapKind::Extension`] (its own tick), the rest lining up (Smart snapping's).
    fn tangent_snap(&self, doc: &Document, at: Point, reach: f64) -> Option<(Point, SnapKind)> {
        let mut best: Option<(Point, SnapKind, f64)> = None;
        if !self.geometry_snapping {
            return None;
        }
        for (_, _, from, s) in shown_spans(doc) {
            let to = s.end();
            // the span's direction leaving its start and arriving at its end
            let (out_dir, in_dir) = match s {
                Segment::Line { .. } => (to - from, to - from),
                Segment::Cubic { c1, c2, .. } => (c1 - from, to - c2),
                Segment::Arc { center, ccw, .. } => {
                    let turn = |r: Point| if ccw { r.perp() } else { -r.perp() };
                    (turn(from - center), turn(to - center))
                }
            };
            // past the start runs back against its direction; past the end, along it
            for (origin, dir, past) in [(from, out_dir, -1.0), (to, in_dir, 1.0)] {
                let Some(dir) = dir.try_normalize() else {
                    continue;
                };
                for (d, along) in [(dir, true), (dir.perp(), false)] {
                    let t = (at - origin).dot(d);
                    let kind = if along && t * past > 0.0 {
                        SnapKind::Extension
                    } else {
                        SnapKind::Aligned
                    };
                    let wanted = if kind == SnapKind::Extension {
                        self.extension
                    } else {
                        self.smart_snapping
                    };
                    let foot = origin + d * t;
                    let gap = foot.distance(at);
                    if wanted && gap <= reach && best.is_none_or(|b| gap < b.2) {
                        best = Some((foot, kind, gap));
                    }
                }
            }
        }
        // TODO(PR 2): an Anchor for an extension, so Auto Constrain can keep a point on it
        best.map(|b| (b.0, b.1))
    }

    fn points(&self, doc: &Document) -> Vec<Snap> {
        let mut out = Vec::new();
        let mut put = |at, kind, on| out.push(Snap { at, kind, on });
        if self.job_center_and_corners {
            for (corner, at) in material_points(doc.job.area()).into_iter().enumerate() {
                let corner = u8::try_from(corner).expect("five points");
                put(at, SnapKind::JobPoint, Some(Anchor::Material { corner }));
            }
        }
        if !self.geometry_snapping {
            return out;
        }
        for (&vector, path) in &doc.vectors {
            if !doc.shown(vector) {
                continue;
            }
            let n = path.segments.len();
            // a closed path's last node is its first
            let node = |k: usize| if path.closed && k == n { 0 } else { k };
            let mut from = path.start;
            if self.span_end_points {
                put(from, SnapKind::End, Some(Anchor::End { vector, node: 0 }));
            }
            for (span, s) in path.segments.iter().enumerate() {
                let to = s.end();
                if self.span_end_points {
                    let node = node(span + 1);
                    put(to, SnapKind::End, Some(Anchor::End { vector, node }));
                }
                if self.span_mid_points {
                    let mid = span_mid(from, *s);
                    put(mid, SnapKind::Mid, Some(Anchor::Mid { vector, span }));
                }
                if let (true, Segment::Arc { center, .. }) = (self.arc_centers, s) {
                    let on = Some(Anchor::Center { vector, span });
                    put(*center, SnapKind::ArcCenter, on);
                }
                if self.quadrants {
                    for (quarter, at) in quadrants(from, *s) {
                        let on = Some(Anchor::Quadrant {
                            vector,
                            span,
                            quarter,
                        });
                        put(at, SnapKind::Quadrant, on);
                    }
                }
                from = to;
            }
            // after the spans, so a circle's own centre names it where the two meet
            if self.object_centers {
                let on = Some(Anchor::ShapeCenter { vector });
                put(path.bounds().center(), SnapKind::ObjectCenter, on);
            }
        }
        out
    }
}

/// Each shown vector's spans: its id, the span's number, where the span starts, and the
/// span.
fn shown_spans(doc: &Document) -> impl Iterator<Item = (EntityId, usize, Point, Segment)> + '_ {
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

/// The spans `at` is within `reach` of, cut into chords that pass within `reach`: each
/// with the number of its span (in the order [`shown_spans`] gives them) and the span's
/// two ends.
fn chords_near(doc: &Document, at: Point, reach: f64) -> Vec<(usize, [Point; 2], [Point; 2])> {
    // ponytail: chords a hundred-thousandth of a mm off the curve; exact solving for
    // arcs and curves if anyone ever needs better than that
    const SAG: f64 = 1e-5;
    let mut out = vec![];
    for (i, (_, _, start, span)) in shown_spans(doc).enumerate() {
        let b = span.bounds(start);
        let pad = glam::DVec2::splat(reach);
        if !crate::geometry::Rect::new(b.min - pad, b.max + pad).contains(at) {
            continue;
        }
        let one = crate::geometry::Path {
            start,
            segments: vec![span],
            closed: false,
        };
        let ends = [start, span.end()];
        for w in one.flatten(SAG).windows(2) {
            if crate::geometry::polyline_distance(w, at) <= reach {
                out.push((i, [w[0], w[1]], ends));
            }
        }
    }
    out
}

/// Where the chords `a` and `b` cross, if they do.
fn chords_cross([a0, a1]: [Point; 2], [b0, b1]: [Point; 2]) -> Option<Point> {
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

#[cfg(test)]
mod tests {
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
}
