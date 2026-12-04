//! Rules put on by hand from the 2D view: which of the six fit what is picked, and for each
//! that fits, the rule made or why it would clash (first come, first stay: a clashing rule
//! is never added). With two shapes picked, the first stays still and the second moves.

use super::held::{is_arc, is_line};
use super::{Clash, ClashWhy, Constraint, can_add, span_start};
use crate::document::{Document, EntityId};
use crate::geometry::{Path, Point, Segment};
use crate::snap::{SnapKind, span_at, span_param};

/// The rules that can be put on by hand, in the order the menus list them.
pub const HAND_KINDS: [SnapKind; 6] = [
    SnapKind::Horizontal,
    SnapKind::Vertical,
    SnapKind::Parallel,
    SnapKind::Equal,
    SnapKind::Concentric,
    SnapKind::Fixed,
];

/// A shape picked for a rule: where it was picked (which of its sides is meant) and the
/// node picked on it, if any (Fixed holds that point rather than the whole shape).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picked {
    pub vector: EntityId,
    pub near: Option<Point>,
    pub node: Option<usize>,
}

/// Why a rule is not offered as ready to add.
#[derive(Clone, Debug, PartialEq)]
pub enum Refused {
    /// It does not fit what is picked (Concentric on a line, Parallel with one shape)
    Unfit,
    /// It fits but would clash with one already kept
    Clash(Box<Clash>),
}

/// One of the six rules for what is picked.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub kind: SnapKind,
    pub made: Result<Constraint, Refused>,
}

/// Each of [`HAND_KINDS`] for `picked` (one shape, or two: the first stays still).
pub fn offers(doc: &Document, picked: &[Picked]) -> Vec<Offer> {
    HAND_KINDS
        .iter()
        .map(|&kind| Offer {
            kind,
            made: match make(doc, picked, kind) {
                None => Err(Refused::Unfit),
                Some(made) => made.map_err(Refused::Clash),
            },
        })
        .collect()
}

/// The side of `path` meant: the one nearest `near`, else its only side (a circle's
/// sides count as one); `None` when that can't be told.
pub fn span_of(path: &Path, near: Option<Point>) -> Option<usize> {
    if let Some(near) = near {
        let gap = |i: usize| {
            let start = span_start(path, i).unwrap_or(path.start);
            let span = path.segments[i];
            span_at(start, span, span_param(start, span, near)).distance(near)
        };
        return (0..path.segments.len()).min_by(|a, b| gap(*a).total_cmp(&gap(*b)));
    }
    let centre = |s: &Segment| match s {
        Segment::Arc { center, .. } => Some(*center),
        _ => None,
    };
    let first = path.segments.first()?;
    let one_circle = centre(first).is_some_and(|c| {
        path.segments
            .iter()
            .all(|s| centre(s).is_some_and(|d| d.distance(c) < 1e-9))
    });
    (path.segments.len() == 1 || one_circle).then_some(0)
}

/// Rule `kind` on `picked`: `None` when it does not fit, else the rule or its clash.
fn make(
    doc: &Document,
    picked: &[Picked],
    kind: SnapKind,
) -> Option<Result<Constraint, Box<Clash>>> {
    let path = |p: &Picked| doc.vectors.get(&p.vector);
    let check = |c: Constraint| can_add(doc, &c).map(|()| c);
    match (kind, picked) {
        (SnapKind::Fixed, [one]) => {
            let p = path(one)?;
            Some(check(match one.node {
                Some(node) => Constraint::fixed_point(p, one.vector, node)?,
                None => Constraint::fixed_shape(p, one.vector),
            }))
        }
        (SnapKind::Horizontal | SnapKind::Vertical, [one]) => {
            let p = path(one)?;
            let span = span_of(p, one.near)?;
            let plumb = kind == SnapKind::Vertical;
            let far = Constraint::level(p, one.vector, span, true, plumb)?;
            // the far end already held: the start end moves instead, if it is free (and if
            // not, why not: held too, or the line's way already set)
            Some(check(far).or_else(|clash| {
                match Constraint::level(p, one.vector, span, false, plumb) {
                    Some(start) if matches!(clash.why, ClashWhy::Held | ClashWhy::Moves) => {
                        check(start)
                    }
                    _ => Err(clash),
                }
            }))
        }
        (_, [still, moving]) => {
            let (sp, mp) = (path(still)?, path(moving)?);
            let (ss, ms) = (span_of(sp, still.near)?, span_of(mp, moving.near)?);
            let lines = is_line(sp, ss) && is_line(mp, ms);
            let arcs = is_arc(sp, ss) && is_arc(mp, ms);
            let (m, s) = (moving.vector, still.vector);
            let c = match kind {
                SnapKind::Parallel if lines => Constraint::parallel(mp, m, ms, s, ss)?,
                SnapKind::Equal if lines => Constraint::equal_length(mp, m, ms, s, ss)?,
                SnapKind::Equal if arcs => Constraint::equal_radius(m, ms, s, ss),
                SnapKind::Concentric if arcs => Constraint::concentric(m, ms, s, ss),
                _ => return None,
            };
            Some(check(c))
        }
        _ => None,
    }
}
