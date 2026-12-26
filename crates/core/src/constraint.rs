//! Constraints: snaps that stay, and rules between shapes that hold until freed.
//!
//! A point placed on a snap (the end or middle of a line, the center of a circle, where a
//! line touches a curve or meets it square on, where two cross, a point along one, a
//! corner of the material) is kept there. When the thing it snapped to moves or changes, the point follows; when the
//! shape it is part of is reshaped on its own, the point is put back on its snap. A shape
//! the person moves whole on its own (drag, Move, arrow keys) goes where it is put and lets
//! go of its snaps. The person also frees a point by picking its snap mark and pressing
//! Delete.
//!
//! Rules between shapes (Horizontal, Vertical, Parallel, Equal, Concentric, Fixed; see
//! [`Constraint::horizontal`] and the rest) are kept until the person frees them: moving or
//! reshaping either shape puts them right again. A new constraint is only added when
//! [`can_add`] says it does not clash with those already there: first come, first stay.
//!
//! Every change goes through [`keeping`] before it is applied (see
//! [`History::apply`](crate::History::apply)): it adds the edits that keep each constraint,
//! so undo takes back the move and the points that followed it as one step.

use crate::change::{Change, Edit};
use crate::document::{Document, EntityId};
use crate::geometry::{Path, Point, Rect, Segment, polyline_distance};
use crate::nodes::{move_node, nodes};
use crate::snap::{
    SnapKind, heading_past, material_points, quadrants, span_at, span_crossings, span_mid,
    touch_and_square,
};
use glam::DAffine2;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub use by_hand::{HAND_KINDS, Offer, Picked, Refused, offers, span_of};
pub use clash::{Clash, ClashWhy, can_add, can_add_to};
pub use held::span_end_node;

mod by_hand;
mod clash;
mod held;

/// What a point is kept on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum Anchor {
    /// A node (where a span starts or ends) of a vector
    End { vector: EntityId, node: usize },
    /// Halfway along a span
    Mid { vector: EntityId, span: usize },
    /// The center of an arc span
    Center { vector: EntityId, span: usize },
    /// The center of a vector's outline box
    ShapeCenter { vector: EntityId },
    /// A corner of the material (0 bottom left, 1 top right, 2 top left, 3 bottom right) or
    /// its center (4)
    Material { corner: u8 },
    /// Where the line to the point, from the node before it, just touches a span
    Tangent { vector: EntityId, span: usize },
    /// Where the line to the point, from the node before it, meets a span at a right angle
    Perpendicular { vector: EntityId, span: usize },
    /// A quarter point of an arc span: `quarter` turns round from its right (0 right, 1
    /// top, 2 left, 3 bottom)
    Quadrant {
        vector: EntityId,
        span: usize,
        quarter: u8,
    },
    /// Where a span crosses a span of another vector (or another of its own)
    Intersection {
        vector: EntityId,
        span: usize,
        other: EntityId,
        other_span: usize,
    },
    /// A point `t` of the way along a span (Nearest): by length on a line, by angle round
    /// an arc
    Along {
        vector: EntityId,
        span: usize,
        t: f64,
    },
    /// `past` mm on past a span's end (`at_end`) or back past its start, the way it heads
    Extension {
        vector: EntityId,
        span: usize,
        at_end: bool,
        past: f64,
    },
    /// Level with a node (Horizontal: the point keeps that node's height)
    Level { vector: EntityId, node: usize },
    /// Straight above or below a node (Vertical: the point keeps that node's across)
    Plumb { vector: EntityId, node: usize },
    /// The line to the point, from the node before it, runs parallel to a line span
    Parallel { vector: EntityId, span: usize },
    /// The line to the point, from the node before it, is as long as a line span
    EqualLength { vector: EntityId, span: usize },
    /// The arc the point is on is as big round as an arc span (with [`Pin::Radius`])
    EqualRadius { vector: EntityId, span: usize },
    /// The arc's center is on an arc span's center (with [`Pin::Center`])
    Concentric { vector: EntityId, span: usize },
    /// Held where it is
    Fixed { at: Point },
}

impl Anchor {
    /// The vector it is on, if any.
    pub fn vector(self) -> Option<EntityId> {
        match self {
            Self::End { vector, .. }
            | Self::Mid { vector, .. }
            | Self::Center { vector, .. }
            | Self::ShapeCenter { vector }
            | Self::Tangent { vector, .. }
            | Self::Perpendicular { vector, .. }
            | Self::Quadrant { vector, .. }
            | Self::Intersection { vector, .. }
            | Self::Along { vector, .. }
            | Self::Extension { vector, .. }
            | Self::Level { vector, .. }
            | Self::Plumb { vector, .. }
            | Self::Parallel { vector, .. }
            | Self::EqualLength { vector, .. }
            | Self::EqualRadius { vector, .. }
            | Self::Concentric { vector, .. } => Some(vector),
            Self::Material { .. } | Self::Fixed { .. } => None,
        }
    }

    /// Every vector it is on: the vector, and the other one a crossing is on.
    pub fn vectors(self) -> impl Iterator<Item = EntityId> {
        let other = match self {
            Self::Intersection { other, .. } => Some(other),
            _ => None,
        };
        self.vector().into_iter().chain(other)
    }

    /// Whether it is a rule held until the person frees it (Horizontal, Fixed…), rather
    /// than a snap: a shape moved whole on its own does not let go of it.
    pub fn held(self) -> bool {
        matches!(
            self,
            Self::Level { .. }
                | Self::Plumb { .. }
                | Self::Parallel { .. }
                | Self::EqualLength { .. }
                | Self::EqualRadius { .. }
                | Self::Concentric { .. }
                | Self::Fixed { .. }
        )
    }

    /// The snap it was made from, for its mark and its name.
    pub fn kind(self) -> SnapKind {
        match self {
            Self::End { .. } => SnapKind::End,
            Self::Mid { .. } => SnapKind::Mid,
            Self::Center { .. } => SnapKind::ArcCenter,
            Self::ShapeCenter { .. } => SnapKind::ObjectCenter,
            Self::Material { .. } => SnapKind::JobPoint,
            Self::Tangent { .. } => SnapKind::Tangent,
            Self::Perpendicular { .. } => SnapKind::Perpendicular,
            Self::Quadrant { .. } => SnapKind::Quadrant,
            Self::Intersection { .. } => SnapKind::Intersection,
            Self::Along { .. } => SnapKind::Nearest,
            Self::Extension { .. } => SnapKind::Extension,
            Self::Level { .. } => SnapKind::Horizontal,
            Self::Plumb { .. } => SnapKind::Vertical,
            Self::Parallel { .. } => SnapKind::Parallel,
            Self::EqualLength { .. } | Self::EqualRadius { .. } => SnapKind::Equal,
            Self::Concentric { .. } => SnapKind::Concentric,
            Self::Fixed { .. } => SnapKind::Fixed,
        }
    }

    /// Whether the point is placed by the line that runs to it (tangent, perpendicular,
    /// parallel, equal length).
    fn needs_line(self) -> bool {
        matches!(
            self,
            Self::Tangent { .. }
                | Self::Perpendicular { .. }
                | Self::Parallel { .. }
                | Self::EqualLength { .. }
        )
    }
}

/// Which point of a vector is kept on its anchor, and how it is kept there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "pin", rename_all = "snake_case")]
pub enum Pin {
    /// One node: kept by moving that node, so the shape stretches (a line's end)
    Node { node: usize },
    /// A point `offset` from the center of the vector's outline box: kept by moving the
    /// whole shape, which keeps its size (a circle drawn from a snapped center)
    Whole { offset: Point },
    /// The center of the vector's arc span `span`: kept by moving the whole shape
    Center { span: usize },
    /// The start of the vector's arc span `span`: kept by growing or shrinking the whole
    /// shape about that arc's center, so the arc's size changes and its center stays
    Radius { span: usize },
}

/// A point kept on what it was snapped to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    /// The vector the point is part of
    pub vector: EntityId,
    pub pin: Pin,
    pub to: Anchor,
}

impl Constraint {
    /// Where the kept point is now, if its vector is here.
    pub fn at(&self, vectors: &BTreeMap<EntityId, Path>) -> Option<Point> {
        pin_at(vectors.get(&self.vector)?, self.pin)
    }

    /// Where its mark is drawn: on the point it keeps, or for a rule on a line, along that
    /// line (its middle, or a third of the way for Equal so the two marks stay apart).
    pub fn mark_at(&self, vectors: &BTreeMap<EntityId, Path>) -> Option<Point> {
        let at = self.at(vectors)?;
        let along = match self.to {
            Anchor::Level { .. } | Anchor::Plumb { .. } | Anchor::Parallel { .. } => 0.5,
            Anchor::EqualLength { .. } => 1.0 / 3.0,
            _ => return Some(at),
        };
        let Pin::Node { node } = self.pin else {
            return Some(at);
        };
        let own = vectors.get(&self.vector)?;
        let from = nodes(own)[held::other_end(self, own, node)?];
        Some(from.lerp(at, along))
    }

    /// The vectors it ties together.
    fn ties(&self, id: EntityId) -> bool {
        self.vector == id || self.to.vectors().any(|v| v == id)
    }
}

fn pin_at(path: &Path, pin: Pin) -> Option<Point> {
    match pin {
        Pin::Node { node } => nodes(path).get(node).copied(),
        Pin::Whole { offset } => Some(path.bounds().center() + offset),
        Pin::Center { span } => match path.segments.get(span)? {
            Segment::Arc { center, .. } => Some(*center),
            _ => None,
        },
        Pin::Radius { span } => match path.segments.get(span)? {
            Segment::Arc { .. } => span_start(path, span),
            _ => None,
        },
    }
}

/// The node before `node` along `path`, which the line to it runs from.
fn node_before(path: &Path, node: usize) -> Option<usize> {
    match node {
        0 if path.closed => Some(nodes(path).len().checked_sub(1)?),
        0 => None,
        k => Some(k - 1),
    }
}

fn span_start(path: &Path, span: usize) -> Option<Point> {
    match span {
        0 => Some(path.start),
        k => path.segments.get(k - 1).map(Segment::end),
    }
}

/// Where `c`'s point belongs now, `near` where it is: `None` when it cannot be put there
/// (what it snapped to is gone, or a line can no longer touch the curve).
fn place(
    c: &Constraint,
    vectors: &BTreeMap<EntityId, Path>,
    material: Rect,
    near: Point,
) -> Option<Point> {
    let target = |v: EntityId| vectors.get(&v);
    let span = |v: EntityId, k: usize| {
        let path = target(v)?;
        Some((span_start(path, k)?, *path.segments.get(k)?))
    };
    match c.to {
        Anchor::End { vector, node } => nodes(target(vector)?).get(node).copied(),
        Anchor::Mid { vector, span: k } => span(vector, k).map(|(from, s)| span_mid(from, s)),
        Anchor::Center { vector, span: k } => match span(vector, k)?.1 {
            Segment::Arc { center, .. } => Some(center),
            _ => None,
        },
        Anchor::ShapeCenter { vector } => Some(target(vector)?.bounds().center()),
        Anchor::Quadrant {
            vector,
            span: k,
            quarter,
        } => {
            let (from, s) = span(vector, k)?;
            quadrants(from, s)
                .into_iter()
                .find(|q| q.0 == quarter)
                .map(|q| q.1)
        }
        Anchor::Material { corner } => material_points(material).get(usize::from(corner)).copied(),
        Anchor::Intersection {
            vector,
            span: k,
            other,
            other_span,
        } => {
            let ((sa, a), (sb, b)) = (span(vector, k)?, span(other, other_span)?);
            span_crossings(sa, a, sb, b)
                .into_iter()
                .min_by(|p, q| p.distance(near).total_cmp(&q.distance(near)))
        }
        Anchor::Along { vector, span: k, t } => span(vector, k).map(|(s, seg)| span_at(s, seg, t)),
        Anchor::Extension {
            vector,
            span: k,
            at_end,
            past,
        } => {
            let (start, seg) = span(vector, k)?;
            let origin = if at_end { seg.end() } else { start };
            Some(origin + heading_past(start, seg, at_end)? * past)
        }
        Anchor::Fixed { at } => Some(at),
        Anchor::Level { .. }
        | Anchor::Plumb { .. }
        | Anchor::Parallel { .. }
        | Anchor::EqualLength { .. }
        | Anchor::EqualRadius { .. }
        | Anchor::Concentric { .. } => held::place(c, vectors, near),
        Anchor::Tangent { vector, span: k } | Anchor::Perpendicular { vector, span: k } => {
            let Pin::Node { node } = c.pin else {
                return None;
            };
            let own = vectors.get(&c.vector)?;
            let from = nodes(own)[node_before(own, node)?];
            let (start, s) = span(vector, k)?;
            let kind = c.to.kind();
            touch_and_square(start, s, from)
                .into_iter()
                .filter(|(_, k)| *k == kind)
                .map(|(at, _)| at)
                .min_by(|a, b| a.distance(near).total_cmp(&b.distance(near)))
        }
    }
}

/// Whether `after` is `before` slid somewhere else, unchanged in shape.
fn translated(before: &Path, after: &Path) -> bool {
    let by = after.start - before.start;
    let (was, now) = (nodes(before), nodes(after));
    by.length() > TOLERANCE
        && before.segments.len() == after.segments.len()
        && was.len() == now.len()
        && was
            .iter()
            .zip(&now)
            .all(|(a, b)| (*a + by).distance(*b) <= 1e-6)
}

/// `path` with `pin` moved to `to`.
fn moved(path: &Path, pin: Pin, to: Point) -> Path {
    match pin {
        Pin::Node { node } => move_node(path, node, to),
        Pin::Whole { .. } | Pin::Center { .. } => match pin_at(path, pin) {
            Some(now) => path.transformed(&DAffine2::from_translation(to - now)),
            None => path.clone(),
        },
        Pin::Radius { span } => {
            let (Some(now), Some(Segment::Arc { center, .. })) =
                (pin_at(path, pin), path.segments.get(span))
            else {
                return path.clone();
            };
            let was = now.distance(*center);
            if was < 1e-12 {
                return path.clone();
            }
            let grow = DAffine2::from_translation(*center)
                * DAffine2::from_scale(glam::DVec2::splat(to.distance(*center) / was))
                * DAffine2::from_translation(-*center);
            path.transformed(&grow)
        }
    }
}

/// What the person is told when a constraint cannot be kept.
fn broken(c: &Constraint) -> String {
    let what = match c.to {
        Anchor::Tangent { .. } => "a line no longer touches its curve (tangent)",
        Anchor::Perpendicular { .. } => "a line can no longer meet its line square on",
        Anchor::Material { .. } => "a point is no longer on the material's corner",
        Anchor::Intersection { .. } => "two lines no longer cross where a point was kept",
        _ => "a point lost what it was snapped to",
    };
    format!("{what}, so that snap was let go; draw it again to snap it again")
}

/// How far a kept point may be from its place and still count as there.
const TOLERANCE: f64 = 1e-9;
/// How many times round the constraints a change may go: a point that follows one that
/// followed another.
const PASSES: usize = 8;

/// The vectors, material and constraints as a change leaves them, and what it touched.
struct After {
    vectors: BTreeMap<EntityId, Path>,
    material: Rect,
    constraints: Vec<Constraint>,
    /// Vectors added or replaced
    touched: BTreeSet<EntityId>,
    removed: BTreeSet<EntityId>,
    job_moved: bool,
}

impl After {
    fn of(doc: &Document, change: &Change) -> Self {
        let mut after = Self {
            vectors: doc.vectors.clone(),
            material: doc.job.area(),
            constraints: doc.constraints.clone(),
            touched: BTreeSet::new(),
            removed: BTreeSet::new(),
            job_moved: false,
        };
        for e in &change.edits {
            match e {
                Edit::Add { id, path }
                | Edit::Replace {
                    id, after: path, ..
                } => {
                    after.vectors.insert(*id, path.clone());
                    after.touched.insert(*id);
                    after.removed.remove(id);
                }
                Edit::Remove { id, .. } => {
                    after.vectors.remove(id);
                    after.removed.insert(*id);
                }
                Edit::SetJob { after: job, .. } => {
                    after.material = job.area();
                    after.job_moved = true;
                }
                Edit::SetConstraints { after: kept, .. } => {
                    kept.clone_into(&mut after.constraints);
                }
                // switching sheets or sides puts vectors away rather than deleting them
                Edit::SetSheets {
                    after: (sheets, _), ..
                } => {
                    for sheet in sheets {
                        after.put_away(&sheet.objects);
                    }
                }
                Edit::SetSide {
                    after: (_, objects),
                    ..
                } => after.put_away(objects),
                _ => {}
            }
        }
        after
    }

    /// Vectors kept in `objects` (another sheet or side) are not deleted.
    fn put_away(&mut self, objects: &crate::document::SheetObjects) {
        for id in objects.vectors.keys() {
            self.removed.remove(id);
        }
        if let Some(other) = &objects.other_side {
            self.put_away(other);
        }
    }

    /// Lets go of the constraints on vectors the change deleted, and on vectors given
    /// more or fewer spans (their nodes are numbered again).
    fn drop_lost(&mut self, doc: &Document, notes: &mut Vec<String>) {
        let removed = &self.removed;
        self.constraints
            .retain(|c| !removed.iter().any(|&id| c.ties(id)));
        let vectors = &self.vectors;
        let renumbered = |id: EntityId| {
            let count = |v: &BTreeMap<EntityId, Path>| v.get(&id).map(|p| p.segments.len());
            matches!(
                (count(&doc.vectors), count(vectors)),
                (Some(was), Some(now)) if was != now
            )
        };
        let before = self.constraints.len();
        // a circle stretched into an ellipse keeps the snaps it still has: its middle, its ends
        let stretched = |id: EntityId| {
            renumbered(id) && is_circle(doc.vectors.get(&id)) && is_curves(vectors.get(&id))
        };
        self.constraints = std::mem::take(&mut self.constraints)
            .into_iter()
            .filter_map(|c| {
                let c = match (stretched(c.vector), c.to.vector().filter(|&v| stretched(v))) {
                    (false, None) => c,
                    (own, on) => {
                        let mut c = c;
                        if own {
                            c.pin = match c.pin {
                                Pin::Center { .. } => Pin::Whole {
                                    offset: Point::ZERO,
                                },
                                Pin::Whole { offset } => Pin::Whole { offset },
                                _ => return None,
                            };
                        }
                        if let Some(v) = on {
                            c.to = on_ellipse(c.to, v, vectors.get(&v)?)?;
                        }
                        c
                    }
                };
                (!renumbered(c.vector) || stretched(c.vector))
                    .then_some(c)
                    .filter(|c| c.to.vectors().all(|v| !renumbered(v) || stretched(v)))
            })
            .collect();
        if self.constraints.len() < before {
            notes.push(
                "A snapped shape's nodes were added or taken away, so its snaps were let go"
                    .to_owned(),
            );
        }
    }

    /// Lets go of the snaps of a shape the person moved whole on its own (a drag, Move,
    /// the arrow keys, Align): it goes where it was put rather than springing back. A snap
    /// still on its anchor after the move (the shape moved with what it snapped to) stays.
    fn drop_moved(&mut self, change: &Change, made: &[Constraint], notes: &mut Vec<String>) {
        let moved: BTreeSet<EntityId> = change
            .edits
            .iter()
            .filter_map(|e| match e {
                Edit::Replace { id, before, after } if translated(before, after) => Some(*id),
                _ => None,
            })
            .collect();
        if moved.is_empty() {
            return;
        }
        let (vectors, material) = (&self.vectors, self.material);
        let count = self.constraints.len();
        self.constraints.retain(|c| {
            made.contains(c)
                || c.to.held()
                || !moved.contains(&c.vector)
                || c.at(vectors).is_some_and(|now| {
                    place(c, vectors, material, now).is_some_and(|to| to.distance(now) <= 1e-6)
                })
        });
        if self.constraints.len() < count {
            notes.push(
                "The moved shape let go of the snap it was drawn from; snap it again to tie it"
                    .to_owned(),
            );
        }
    }

    /// Puts every constraint stirred by the change (or new in it) back on its anchor, over
    /// a few passes for points that follow points; lets go, with a note, of those that
    /// cannot be kept.
    fn solve(&mut self, made: &[Constraint], notes: &mut Vec<String>) {
        let mut touched = self.touched.clone();
        for _ in 0..PASSES {
            let mut moved_now = BTreeSet::new();
            let mut keep = Vec::with_capacity(self.constraints.len());
            for c in &self.constraints {
                let stirred = touched.iter().any(|&id| c.ties(id))
                    || (self.job_moved && matches!(c.to, Anchor::Material { .. }))
                    || made.contains(c);
                // a vector on another sheet: left as it is until it is back
                let here = self.vectors.contains_key(&c.vector)
                    && c.to.vectors().all(|v| self.vectors.contains_key(&v));
                if !stirred || !here {
                    keep.push(*c);
                    continue;
                }
                let placed = c
                    .at(&self.vectors)
                    .and_then(|now| Some((now, place(c, &self.vectors, self.material, now)?)));
                let Some((now, to)) = placed else {
                    // a rule is held until freed, even while it cannot be met
                    if c.to.held() {
                        notes.push(powerwhittle_i18n::tr!(
                            "constraint-held-not-met",
                            kind = c.to.kind().label().to_lowercase()
                        ));
                        keep.push(*c);
                    } else {
                        notes.push(broken(c));
                    }
                    continue;
                };
                if to.distance(now) > TOLERANCE {
                    let path = moved(&self.vectors[&c.vector], c.pin, to);
                    self.vectors.insert(c.vector, path);
                    moved_now.insert(c.vector);
                }
                keep.push(*c);
            }
            self.constraints = keep;
            if moved_now.is_empty() {
                break;
            }
            touched = moved_now;
        }
    }
}

/// Whether `path` is a circle: closed, all arcs round one center.
fn is_circle(path: Option<&Path>) -> bool {
    let Some(path) = path.filter(|p| p.closed && !p.segments.is_empty()) else {
        return false;
    };
    let mut centres = path.segments.iter().map(|s| match s {
        Segment::Arc { center, .. } => Some(*center),
        _ => None,
    });
    let Some(Some(first)) = centres.next() else {
        return false;
    };
    centres.all(|c| c.is_some_and(|c| c.distance(first) < 1e-9))
}

/// Whether `path` is closed and has no arcs: a circle stretched or skewed is curves.
fn is_curves(path: Option<&Path>) -> bool {
    path.is_some_and(|p| p.closed && !p.segments.iter().any(|s| matches!(s, Segment::Arc { .. })))
}

/// What a snap `to` on circle `vector` is on once it is the ellipse `now`: its middle, or the
/// node at the end it was the quarter point of. None for snaps an ellipse has no like of
/// (along it, touching it, as big round as it).
fn on_ellipse(to: Anchor, vector: EntityId, now: &Path) -> Option<Anchor> {
    match to {
        Anchor::Center { .. } | Anchor::Concentric { .. } | Anchor::ShapeCenter { .. } => {
            Some(Anchor::ShapeCenter { vector })
        }
        Anchor::Quadrant { quarter, .. } => {
            let b = now.bounds();
            let c = b.center();
            let end = match quarter {
                0 => Point::new(b.max.x, c.y),
                1 => Point::new(c.x, b.max.y),
                2 => Point::new(b.min.x, c.y),
                _ => Point::new(c.x, b.min.y),
            };
            let reach = 1e-6 * b.size().length().max(1.0);
            let node = nodes(now).iter().position(|n| n.distance(end) < reach)?;
            Some(Anchor::End { vector, node })
        }
        _ => None,
    }
}

/// `change` with the edits that keep every constraint added: points whose snaps moved (or
/// whose own shape moved) put back on them, and constraints on removed vectors, or that
/// can no longer be kept, dropped with a note.
#[must_use]
pub fn keeping(doc: &Document, change: Change) -> Change {
    let made_some = change
        .edits
        .iter()
        .any(|e| matches!(e, Edit::SetConstraints { .. }));
    if doc.constraints.is_empty() && !made_some {
        return change;
    }
    let mut after = After::of(doc, &change);
    let made: Vec<Constraint> = after
        .constraints
        .iter()
        .filter(|c| !doc.constraints.contains(c))
        .copied()
        .collect();
    let before = after.constraints.clone();
    let start = after.vectors.clone();
    let mut notes = vec![];
    after.drop_lost(doc, &mut notes);
    after.drop_moved(&change, &made, &mut notes);
    after.solve(&made, &mut notes);
    let mut out = change;
    let mut put_back = false;
    for (id, now) in &after.vectors {
        if let Some(was) = start.get(id).filter(|was| *was != now) {
            put_back |= after.touched.contains(id);
            out.edits.push(Edit::Replace {
                id: *id,
                before: was.clone(),
                after: now.clone(),
            });
        }
    }
    if put_back {
        notes.push(
            "Snapped points were kept on their snaps; to free one, click its snap mark and \
             press Delete"
                .to_owned(),
        );
    }
    if after.constraints != before {
        out.edits.push(Edit::SetConstraints {
            before,
            after: after.constraints,
        });
    }
    notes.dedup();
    out.notes.extend(notes);
    out
}

/// Constraints for a vector just made from a drawing, from where its points snapped:
/// `snaps` are the snapped points with what they snapped to. A drawn line's nodes stretch
/// to stay on their snaps (`stretch`); any other shape is moved whole, by the first of its
/// points that snapped. Only snaps on the shape count: one left from a click that drew
/// nothing is not tied to a shape typed in somewhere else.
pub fn pins(
    path: &Path,
    vector: EntityId,
    snaps: &[(Point, Anchor)],
    stretch: bool,
) -> Vec<Constraint> {
    const NEAR: f64 = 1e-6;
    let mut out: Vec<Constraint> = vec![];
    let points = nodes(path);
    for &(at, to) in snaps {
        // never onto itself
        if to.vectors().any(|v| v == vector) {
            continue;
        }
        if stretch {
            let Some(node) = points.iter().position(|p| p.distance(at) <= NEAR) else {
                continue;
            };
            if to.needs_line() && node_before(path, node).is_none() {
                continue;
            }
            let pin = Pin::Node { node };
            // one snap for each node: the last placed there wins
            out.retain(|c| c.pin != pin);
            out.push(Constraint { vector, pin, to });
        } else if out.is_empty() && !to.needs_line() && lies_on(path, at) {
            let offset = at - path.bounds().center();
            out.push(Constraint {
                vector,
                pin: Pin::Whole { offset },
                to,
            });
        }
    }
    out
}

/// Whether `at` is a point of `path`'s: on its outline or at its middle (a circle drawn
/// from a snapped center). The middle is the middle of its box or of its nodes, as a
/// five-point star or a pentagon drawn from its center is not centered in its box. A snap
/// from a click that drew nothing lies elsewhere.
fn lies_on(path: &Path, at: Point) -> bool {
    const NEAR: f64 = 1e-3;
    let points = nodes(path);
    #[expect(clippy::cast_precision_loss, reason = "a shape's node count")]
    let mean = points.iter().fold(Point::ZERO, |sum, &q| sum + q) / points.len().max(1) as f64;
    path.bounds().center().distance(at) <= NEAR
        || mean.distance(at) <= NEAR
        || polyline_distance(&path.flatten(NEAR / 10.0), at) <= NEAR
}

/// `existing` with `made` added: a point snapped again is kept on its new snap only, and
/// a shape moved whole by one snap only.
pub fn merged(existing: &[Constraint], made: Vec<Constraint>) -> Vec<Constraint> {
    let same = |a: &Constraint, b: &Constraint| {
        a.vector == b.vector
            && match (a.pin, b.pin) {
                (Pin::Node { node: x }, Pin::Node { node: y })
                | (Pin::Radius { span: x }, Pin::Radius { span: y }) => x == y,
                (
                    Pin::Whole { .. } | Pin::Center { .. },
                    Pin::Whole { .. } | Pin::Center { .. },
                ) => true,
                _ => false,
            }
    };
    let mut out: Vec<Constraint> = existing
        .iter()
        .filter(|c| !made.iter().any(|m| same(c, m)))
        .copied()
        .collect();
    out.extend(made);
    out
}

impl Document {
    /// The kept points and what they are kept on, for their marks: index into
    /// `constraints`, where the point is, and the snap it was made from.
    pub fn constraint_marks(&self) -> Vec<(usize, Point, SnapKind)> {
        self.constraints
            .iter()
            .enumerate()
            .filter_map(|(i, c)| Some((i, c.mark_at(&self.vectors)?, c.to.kind())))
            .collect()
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_by_hand;
#[cfg(test)]
mod tests_rules;
