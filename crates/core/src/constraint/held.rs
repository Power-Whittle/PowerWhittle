//! Rules between shapes that hold until freed: Horizontal, Vertical, Parallel, Equal,
//! Concentric and Fixed. Each is a [`Constraint`] like a kept snap: one point of a shape
//! (a line's far end, an arc's centre or size, a node, the whole shape) kept where the rule
//! puts it.

use super::{Anchor, Constraint, Pin, node_before, span_start};
use crate::document::EntityId;
use crate::geometry::{Path, Point, Segment};
use crate::nodes::nodes;
use std::collections::BTreeMap;

/// The node span `span` of `path` runs to (the first again for a closed path's last span).
pub fn span_end_node(path: &Path, span: usize) -> Option<usize> {
    let n = path.segments.len();
    (span < n).then(|| {
        if path.closed && span + 1 == n {
            0
        } else {
            span + 1
        }
    })
}

/// A line span's start and end.
fn line(path: &Path, span: usize) -> Option<(Point, Point)> {
    match path.segments.get(span)? {
        Segment::Line { to } => Some((span_start(path, span)?, *to)),
        _ => None,
    }
}

/// An arc span's centre and radius.
fn arc(path: &Path, span: usize) -> Option<(Point, f64)> {
    match path.segments.get(span)? {
        Segment::Arc { center, .. } => Some((*center, span_start(path, span)?.distance(*center))),
        _ => None,
    }
}

impl Constraint {
    /// Line span `span` of `vector` kept level: its far end keeps its start's height.
    pub fn horizontal(path: &Path, vector: EntityId, span: usize) -> Option<Self> {
        Self::level(path, vector, span, true, false)
    }

    /// Line span `span` of `vector` kept upright: its far end stays straight above or
    /// below its start.
    pub fn vertical(path: &Path, vector: EntityId, span: usize) -> Option<Self> {
        Self::level(path, vector, span, true, false).map(|c| Self {
            to: match c.to {
                Anchor::Level { vector, node } => Anchor::Plumb { vector, node },
                other => other,
            },
            ..c
        })
    }

    /// Line span `span` of `vector` kept level (`plumb`: upright) by moving its far end
    /// (`far`), else its start end, the other end staying where it is.
    pub fn level(
        path: &Path,
        vector: EntityId,
        span: usize,
        far: bool,
        plumb: bool,
    ) -> Option<Self> {
        line(path, span)?;
        let end = span_end_node(path, span)?;
        let (node, other) = if far { (end, span) } else { (span, end) };
        let to = if plumb {
            Anchor::Plumb {
                vector,
                node: other,
            }
        } else {
            Anchor::Level {
                vector,
                node: other,
            }
        };
        Some(Self {
            vector,
            pin: Pin::Node { node },
            to,
        })
    }

    /// Line span `span` of `vector` kept parallel to line span `other_span` of `other`.
    pub fn parallel(
        path: &Path,
        vector: EntityId,
        span: usize,
        other: EntityId,
        other_span: usize,
    ) -> Option<Self> {
        Self::on_line(path, vector, span, |_| Anchor::Parallel {
            vector: other,
            span: other_span,
        })
    }

    /// Line span `span` of `vector` kept as long as line span `other_span` of `other`.
    pub fn equal_length(
        path: &Path,
        vector: EntityId,
        span: usize,
        other: EntityId,
        other_span: usize,
    ) -> Option<Self> {
        Self::on_line(path, vector, span, |_| Anchor::EqualLength {
            vector: other,
            span: other_span,
        })
    }

    /// Arc span `span` of `vector` kept as big round as arc span `other_span` of `other`:
    /// the shape grows or shrinks about that arc's centre.
    pub fn equal_radius(vector: EntityId, span: usize, other: EntityId, other_span: usize) -> Self {
        Self {
            vector,
            pin: Pin::Radius { span },
            to: Anchor::EqualRadius {
                vector: other,
                span: other_span,
            },
        }
    }

    /// Arc span `span` of `vector` kept on the centre of arc span `other_span` of `other`:
    /// the shape moves whole.
    pub fn concentric(vector: EntityId, span: usize, other: EntityId, other_span: usize) -> Self {
        Self {
            vector,
            pin: Pin::Center { span },
            to: Anchor::Concentric {
                vector: other,
                span: other_span,
            },
        }
    }

    /// Node `node` of `vector` held where it is now.
    pub fn fixed_point(path: &Path, vector: EntityId, node: usize) -> Option<Self> {
        Some(Self {
            vector,
            pin: Pin::Node { node },
            to: Anchor::Fixed {
                at: *nodes(path).get(node)?,
            },
        })
    }

    /// The whole of `vector` held where it is now (its outline box's centre stays put).
    pub fn fixed_shape(path: &Path, vector: EntityId) -> Self {
        Self {
            vector,
            pin: Pin::Whole {
                offset: Point::ZERO,
            },
            to: Anchor::Fixed {
                at: path.bounds().center(),
            },
        }
    }

    /// A rule on line span `span`, kept by moving its far end; `to` from its start node.
    fn on_line(
        path: &Path,
        vector: EntityId,
        span: usize,
        to: impl FnOnce(usize) -> Anchor,
    ) -> Option<Self> {
        line(path, span)?;
        let end = span_end_node(path, span)?;
        Some(Self {
            vector,
            pin: Pin::Node { node: end },
            to: to(node_before(path, end)?),
        })
    }
}

/// Where a rule's point belongs now, `near` where it is.
pub(super) fn place(
    c: &Constraint,
    vectors: &BTreeMap<EntityId, Path>,
    near: Point,
) -> Option<Point> {
    let own = vectors.get(&c.vector)?;
    // the start of the line that runs to the kept node
    let from = || match c.pin {
        Pin::Node { node } => Some(nodes(own)[node_before(own, node)?]),
        _ => None,
    };
    match c.to {
        Anchor::Level { vector, node } => {
            let level = nodes(vectors.get(&vector)?).get(node)?.y;
            Some(Point::new(near.x, level))
        }
        Anchor::Plumb { vector, node } => {
            let across = nodes(vectors.get(&vector)?).get(node)?.x;
            Some(Point::new(across, near.y))
        }
        Anchor::Parallel { vector, span } => {
            let (a, b) = line(vectors.get(&vector)?, span)?;
            let d = (b - a).try_normalize()?;
            let start = from()?;
            let run = near - start;
            let way = if run.dot(d) < 0.0 { -1.0 } else { 1.0 };
            Some(start + d * run.length() * way)
        }
        Anchor::EqualLength { vector, span } => {
            let (a, b) = line(vectors.get(&vector)?, span)?;
            let start = from()?;
            Some(start + (near - start).try_normalize()? * a.distance(b))
        }
        Anchor::EqualRadius { vector, span } => {
            let (_, r) = arc(vectors.get(&vector)?, span)?;
            let Pin::Radius { span: own_span } = c.pin else {
                return None;
            };
            let (center, _) = arc(own, own_span)?;
            Some(center + (near - center).try_normalize()? * r)
        }
        Anchor::Concentric { vector, span } => arc(vectors.get(&vector)?, span).map(|a| a.0),
        _ => None,
    }
}

/// The other end of the line a rule on kept node `node` of `c` is about: for Horizontal and
/// Vertical the node it keeps level with (either end may be the kept one), else the node
/// before it.
pub(super) fn other_end(c: &Constraint, path: &Path, node: usize) -> Option<usize> {
    match c.to {
        Anchor::Level {
            vector,
            node: other,
        }
        | Anchor::Plumb {
            vector,
            node: other,
        } if vector == c.vector => Some(other),
        _ => node_before(path, node),
    }
}

/// The span joining nodes `a` and `b` of `path`, either way round.
pub(super) fn span_between(path: &Path, a: usize, b: usize) -> Option<usize> {
    if span_end_node(path, a) == Some(b) {
        Some(a)
    } else if span_end_node(path, b) == Some(a) {
        Some(b)
    } else {
        None
    }
}

/// Whether span `span` of `path` is a line (Horizontal, Vertical, Parallel, Equal length).
pub(super) fn is_line(path: &Path, span: usize) -> bool {
    line(path, span).is_some()
}

/// Whether span `span` of `path` is an arc (Concentric, Equal size).
pub(super) fn is_arc(path: &Path, span: usize) -> bool {
    arc(path, span).is_some()
}
