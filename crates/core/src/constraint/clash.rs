//! First come, first stay: a new constraint is only added when it does not clash with
//! those already there. It clashes when it is already kept, when it sets what another
//! already sets (a line's direction, a line's length, an arc's size), when it would pull on
//! a point or shape another already holds as far as it can be held, or when it does not
//! suit what it is put on. Those already there never move, pause or go.

use super::held::{is_arc, is_line, other_end, span_between};
use super::{Anchor, Constraint, Pin};
use crate::document::{Document, EntityId};
use crate::geometry::Path;
use std::collections::BTreeMap;

/// Why a constraint was not added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClashWhy {
    /// The same rule is already kept
    Already,
    /// A line's direction is already set
    Direction,
    /// A line's length is already set
    Length,
    /// An arc's size is already set
    Radius,
    /// The point (or the whole shape) is already held as far as it can be
    Held,
    /// The shape is held whole, so its points can't be pulled on their own, or its points
    /// are held, so it can't be moved whole
    Moves,
    /// It does not suit what it was put on (Horizontal on a curve, Concentric on a line)
    Unsuited,
}

/// A constraint that was not added, why, and the one already there that it clashes with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clash {
    pub why: ClashWhy,
    /// The constraint already kept that it clashes with
    pub with: Option<Constraint>,
    /// The one that was not added
    pub new: Constraint,
}

impl Clash {
    /// What the person is told, in plain words.
    pub fn words(&self) -> String {
        let name = |c: Constraint| c.to.kind().label().to_lowercase();
        let kind = name(self.new);
        let with = self.with.map_or_else(String::new, name);
        let key = match self.why {
            ClashWhy::Already => "clash-already",
            ClashWhy::Direction => "clash-direction",
            ClashWhy::Length => "clash-length",
            ClashWhy::Radius => "clash-radius",
            ClashWhy::Held => "clash-held",
            ClashWhy::Moves => "clash-moves",
            ClashWhy::Unsuited => "clash-unsuited",
        };
        powerwhittle_i18n::tr!(key, kind = kind, with = with)
    }
}

/// What a constraint takes up of the shapes' freedom to move.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Claim {
    /// `count` of a node's two ways to move (across and up)
    Node(EntityId, usize, u8),
    /// A line span's direction
    Direction(EntityId, usize),
    /// A line span's length
    Length(EntityId, usize),
    /// An arc span's size (the whole shape grows about it)
    Radius(EntityId),
    /// Where the whole shape is
    Whole(EntityId),
}

/// The line span a rule on kept node `node` is about (see [`other_end`]): from the shape
/// when it is here, else (a shape being drawn) the span just before the node.
fn rule_span(c: &Constraint, vectors: &BTreeMap<EntityId, Path>, node: usize) -> Option<usize> {
    match vectors.get(&c.vector) {
        Some(path) => span_between(path, node, other_end(c, path, node)?),
        None => node.checked_sub(1),
    }
}

fn claims(c: &Constraint, vectors: &BTreeMap<EntityId, Path>) -> Vec<Claim> {
    let v = c.vector;
    match c.pin {
        Pin::Node { node } => {
            let span = rule_span(c, vectors, node);
            let (moves, also) = match c.to {
                Anchor::Level { .. } | Anchor::Plumb { .. } | Anchor::Parallel { .. } => {
                    (1, span.map(|s| Claim::Direction(v, s)))
                }
                Anchor::EqualLength { .. } => (1, span.map(|s| Claim::Length(v, s))),
                Anchor::Tangent { .. } | Anchor::Perpendicular { .. } => {
                    (2, span.map(|s| Claim::Direction(v, s)))
                }
                _ => (2, None),
            };
            // the plainer reason first: a direction or length set twice before a point
            // pulled two ways
            also.into_iter()
                .chain([Claim::Node(v, node, moves)])
                .collect()
        }
        Pin::Whole { .. } | Pin::Center { .. } => vec![Claim::Whole(v)],
        Pin::Radius { .. } => vec![Claim::Radius(v)],
    }
}

/// A vector and one of its spans.
type SpanOf = (EntityId, usize);

/// The same rule either way round: a Parallel, Equal or Concentric pair named from the
/// other side.
fn same_rule(a: &Constraint, b: &Constraint) -> bool {
    if a == b {
        return true;
    }
    let pair = |c: &Constraint| -> Option<(u8, SpanOf, SpanOf)> {
        let own_span = match c.pin {
            Pin::Center { span } | Pin::Radius { span } => Some(span),
            Pin::Node { .. } | Pin::Whole { .. } => None,
        };
        let (kind, other) = match c.to {
            Anchor::Parallel { vector, span } => (0, (vector, span)),
            Anchor::EqualLength { vector, span } => (1, (vector, span)),
            Anchor::EqualRadius { vector, span } => (2, (vector, span)),
            Anchor::Concentric { vector, span } => (3, (vector, span)),
            _ => return None,
        };
        Some((kind, (c.vector, own_span.unwrap_or(usize::MAX)), other))
    };
    match (pair(a), pair(b)) {
        // a line rule names its own span by its far end: compare the vectors only
        (Some((ka, oa, ta)), Some((kb, ob, tb))) if ka == kb => {
            let close = |x: (EntityId, usize), y: (EntityId, usize)| {
                x.0 == y.0 && (x.1 == y.1 || x.1 == usize::MAX || y.1 == usize::MAX)
            };
            close(oa, tb) && close(ta, ob)
        }
        _ => false,
    }
}

/// Whether `new` suits the shapes it is put on.
fn suits(new: &Constraint, vectors: &BTreeMap<EntityId, Path>) -> bool {
    let line_at = |v: EntityId, s: usize| vectors.get(&v).is_none_or(|p| is_line(p, s));
    let arc_at = |v: EntityId, s: usize| vectors.get(&v).is_some_and(|p| is_arc(p, s));
    match (new.pin, new.to) {
        (_, Anchor::Parallel { vector, span } | Anchor::EqualLength { vector, span }) => {
            vectors.get(&vector).is_some_and(|p| is_line(p, span))
                && line_into(new, vectors)
                    .is_none_or(|(v, s)| line_at(v, s) && (v, s) != (vector, span))
        }
        (
            Pin::Radius { span: own } | Pin::Center { span: own },
            Anchor::EqualRadius { vector, span } | Anchor::Concentric { vector, span },
        ) => arc_at(new.vector, own) && arc_at(vector, span) && (new.vector, own) != (vector, span),
        (_, Anchor::EqualRadius { .. } | Anchor::Concentric { .. }) => false,
        (_, Anchor::Level { .. } | Anchor::Plumb { .. }) => {
            line_into(new, vectors).is_none_or(|(v, s)| line_at(v, s))
        }
        _ => true,
    }
}

/// The line span that runs to `c`'s kept node, when there is one.
fn line_into(c: &Constraint, vectors: &BTreeMap<EntityId, Path>) -> Option<(EntityId, usize)> {
    let Pin::Node { node } = c.pin else {
        return None;
    };
    Some((c.vector, rule_span(c, vectors, node)?))
}

/// Whether `new` can join the job's constraints, or what it clashes with.
pub fn can_add(doc: &Document, new: &Constraint) -> Result<(), Box<Clash>> {
    can_add_to(&doc.constraints, &doc.vectors, new)
}

/// Whether `new` can join `existing` (on `vectors`), or what it clashes with: the first of
/// them it clashes with is named.
pub fn can_add_to(
    existing: &[Constraint],
    vectors: &BTreeMap<EntityId, Path>,
    new: &Constraint,
) -> Result<(), Box<Clash>> {
    let clash = |why, with| {
        Err(Box::new(Clash {
            why,
            with,
            new: *new,
        }))
    };
    if !suits(new, vectors) {
        return clash(ClashWhy::Unsuited, None);
    }
    let mine = claims(new, vectors);
    for old in existing {
        if same_rule(old, new) {
            return clash(ClashWhy::Already, Some(*old));
        }
        for theirs in claims(old, vectors) {
            for &claim in &mine {
                let why = match (claim, theirs) {
                    _ if claim != theirs => None,
                    (Claim::Direction(..), _) => Some(ClashWhy::Direction),
                    (Claim::Length(..), _) => Some(ClashWhy::Length),
                    (Claim::Radius(..), _) => Some(ClashWhy::Radius),
                    (Claim::Whole(..), _) => Some(ClashWhy::Held),
                    _ => None,
                }
                .or(match (claim, theirs) {
                    (
                        Claim::Node(vector, node, wants),
                        Claim::Node(held_vector, held_node, held),
                    ) if (vector, node) == (held_vector, held_node) && wants + held > 2 => {
                        Some(ClashWhy::Held)
                    }
                    (Claim::Whole(a), Claim::Node(b, ..))
                    | (Claim::Node(a, ..), Claim::Whole(b))
                        if a == b =>
                    {
                        Some(ClashWhy::Moves)
                    }
                    _ => None,
                });
                if let Some(why) = why {
                    return clash(why, Some(*old));
                }
            }
        }
    }
    Ok(())
}
