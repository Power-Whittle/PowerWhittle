//! Snapping: points the pointer jumps to while drawing or moving nodes. Snapping
//! Options (F4) choose them: geometry (span ends and middles, arc centres, object centres),
//! the job's centre and corners, and a grid. Smart snapping lines the pointer up with those
//! points across or up and down when none is near, and puts it on the tangent of a span
//! where the span ends, or square to that tangent. A line's far end also snaps, as a CAD
//! program's object snaps do, to where the line would meet a span square on (Perpendicular)
//! or just touch a curve (Tangent). Each snap says what kind it is, so the view can mark it.

use crate::constraint::Anchor;
pub(crate) use spans::{
    heading_past, material_points, quadrants, span_at, span_crossings, span_mid, span_param,
    touch_and_square,
};
use spans::{shown_spans, spans_near};

mod spans;
use crate::document::Document;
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
    /// A line kept level (a constraint, not a snap)
    Horizontal,
    /// A line kept upright (a constraint, not a snap)
    Vertical,
    /// A line kept parallel to another (a constraint, not a snap)
    Parallel,
    /// Two lines kept as long, or two circles as big (a constraint, not a snap)
    Equal,
    /// A circle kept on another's centre (a constraint, not a snap)
    Concentric,
    /// A point or shape held where it is (a constraint, not a snap)
    Fixed,
    /// A point of the snap grid
    Grid,
}

impl SnapKind {
    /// Every kind.
    pub const ALL: [Self; 20] = [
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
        Self::Horizontal,
        Self::Vertical,
        Self::Parallel,
        Self::Equal,
        Self::Concentric,
        Self::Fixed,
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
            Self::Horizontal => "Horizontal",
            Self::Vertical => "Vertical",
            Self::Parallel => "Parallel",
            Self::Equal => "Equal",
            Self::Concentric => "Concentric",
            Self::Fixed => "Fixed",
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
            Self::Horizontal => "the line is kept level",
            Self::Vertical => "the line is kept straight up and down",
            Self::Parallel => "the line is kept parallel to another",
            Self::Equal => "kept as long as another line, or as big as another circle",
            Self::Concentric => "the circle is kept on another's center",
            Self::Fixed => "held where it is",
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
    /// Whether anything snaps at all: the grid, the material's points, shapes or lining up.
    pub fn anything_on(&self) -> bool {
        self.snap_to_grid
            || self.job_center_and_corners
            || self.geometry_snapping
            || self.smart_snapping
    }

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

    /// The snap points a point `at` (one Smart snapping lined up) lines up with: the
    /// nearest straight above or below it, and the nearest level with it, for the view to
    /// light them and draw the guide lines to them. None with Smart snapping off.
    pub fn lined_up_with(&self, doc: &Document, at: Point) -> Vec<Point> {
        const ON: f64 = 1e-9;
        if !self.smart_snapping {
            return vec![];
        }
        let points = self.points(doc);
        let nearest = |on_line: &dyn Fn(Point) -> bool| {
            points
                .iter()
                .map(|s| s.at)
                .filter(|p| on_line(*p) && p.distance(at) > ON)
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
        };
        let above = nearest(&|p| (p.x - at.x).abs() <= ON);
        let level = nearest(&|p| (p.y - at.y).abs() <= ON);
        above.into_iter().chain(level).collect()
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
        let near = spans_near(doc, at, reach);
        let mut out = vec![];
        for (k, &(va, ka, sa, a)) in near.iter().enumerate() {
            for &(vb, kb, sb, b) in &near[k + 1..] {
                let ends = [sa, a.end(), sb, b.end()];
                for p in span_crossings(sa, a, sb, b) {
                    let at_an_end = ends.iter().any(|e| e.distance(p) <= 1e-6);
                    if at_an_end || p.distance(at) > reach {
                        continue;
                    }
                    let anchor = Anchor::Intersection {
                        vector: va,
                        span: ka,
                        other: vb,
                        other_span: kb,
                    };
                    out.push(Snap::on(p, SnapKind::Intersection, anchor));
                }
            }
        }
        out
    }

    /// The point on a span nearest `at`, within `reach` (Nearest): where a line from the
    /// pointer meets the span square on, or one of its ends; kept that far along the span.
    fn nearest_on(&self, doc: &Document, at: Point, reach: f64) -> Option<Snap> {
        if !(self.geometry_snapping && self.nearest) {
            return None;
        }
        spans_near(doc, at, reach)
            .into_iter()
            .flat_map(|(vector, span, start, seg)| {
                let feet = touch_and_square(start, seg, at)
                    .into_iter()
                    .filter(|q| q.1 == SnapKind::Perpendicular)
                    .map(|q| q.0);
                feet.chain([start, seg.end()]).map(move |p| {
                    let t = span_param(start, seg, p);
                    Snap::on(p, SnapKind::Nearest, Anchor::Along { vector, span, t })
                })
            })
            .filter(|s| s.at.distance(at) <= reach)
            .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))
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
            .flatten();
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
    /// [`SnapKind::Extension`] (its own tick, kept that far past the end), the rest lining
    /// up (Smart snapping's).
    fn tangent_snap(&self, doc: &Document, at: Point, reach: f64) -> Option<Snap> {
        if !self.geometry_snapping {
            return None;
        }
        let mut best: Option<(Snap, f64)> = None;
        for (vector, span, start, seg) in shown_spans(doc) {
            for (origin, at_end) in [(start, false), (seg.end(), true)] {
                let Some(past) = heading_past(start, seg, at_end) else {
                    continue;
                };
                for (d, along) in [(past, true), (past.perp(), false)] {
                    let t = (at - origin).dot(d);
                    let foot = origin + d * t;
                    let gap = foot.distance(at);
                    let snap = if along && t > 0.0 {
                        let anchor = Anchor::Extension {
                            vector,
                            span,
                            at_end,
                            past: t,
                        };
                        self.extension
                            .then(|| Snap::on(foot, SnapKind::Extension, anchor))
                    } else {
                        self.smart_snapping
                            .then(|| Snap::free(foot, SnapKind::Aligned))
                    };
                    if let Some(snap) = snap
                        && gap <= reach
                        && best.is_none_or(|b| gap < b.1)
                    {
                        best = Some((snap, gap));
                    }
                }
            }
        }
        best.map(|b| b.0)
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

#[cfg(test)]
mod tests;
