//! Trim Objects (Trim selected objects to last selected objects): every selected vector is
//! cut where it crosses the boundary: the closed vector marked 1, else the one picked last
//! (and the rest of its group), and the
//! pieces inside it, or outside it, are cleared away. The boundary itself stays.

use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point, inside};
use powerwhittle_core::selection::End;
use powerwhittle_core::trace::{Fit, fit};
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct TrimObjects;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Clear {
    /// What lies outside the boundary goes
    #[default]
    OutsideBoundary,
    /// What lies inside the boundary goes
    InsideBoundary,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Which side of the boundary is trimmed away
    pub clear: Clear,
    /// Turn the trimmed pieces back into curves rather than many short lines
    pub refit_curves_after_clipping: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            clear: Clear::OutsideBoundary,
            refit_curves_after_clipping: true,
        }
    }
}

/// Where segments ab and cd cross, as a share of ab.
fn crossing(from: Point, to: Point, other: (Point, Point)) -> Option<f64> {
    let (r, s) = (to - from, other.1 - other.0);
    let den = r.perp_dot(s);
    if den.abs() < 1e-12 {
        return None;
    }
    let t = (other.0 - from).perp_dot(s) / den;
    let u = (other.0 - from).perp_dot(r) / den;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some(t)
}

/// How close two points must be to count as the same cut.
const SAME_POINT: f64 = 1e-9;

/// `points` (a run; a closed ring repeats its first point last) cut where it crosses `rings`,
/// and whether the run's first point is itself a cut (it lies on a ring). A crossing exactly
/// at a vertex, or one found twice where two ring edges meet, counts once.
fn pieces(points: &[Point], rings: &[Vec<Point>]) -> (Vec<Vec<Point>>, bool) {
    let mut out = vec![vec![points[0]]];
    let mut starts_on_cut = false;
    let last_pair = points.len().saturating_sub(2);
    for (i, pair) in points.windows(2).enumerate() {
        let mut cuts: Vec<f64> = rings
            .iter()
            .flat_map(|ring| {
                ring.iter()
                    .zip(ring.iter().cycle().skip(1))
                    .filter_map(|(&a, &b)| crossing(pair[0], pair[1], (a, b)))
                    .collect::<Vec<_>>()
            })
            .collect();
        cuts.sort_by(f64::total_cmp);
        for t in cuts {
            let at = pair[0].lerp(pair[1], t);
            if at.distance(pair[1]) < SAME_POINT {
                // the next span starts here and finds it; the run's end is its start again
                if i == last_pair {
                    starts_on_cut = true;
                }
                continue;
            }
            let piece = out.last_mut().expect("never empty");
            if at.distance(*piece.last().expect("never empty")) < SAME_POINT {
                if piece.len() > 1 {
                    out.push(vec![at]); // a cut at a vertex
                } else if out.len() == 1 {
                    starts_on_cut = true;
                }
                continue;
            }
            piece.push(at);
            out.push(vec![at]);
        }
        out.last_mut().expect("never empty").push(pair[1]);
    }
    out.retain(|p| p.len() > 1);
    (out, starts_on_cut)
}

impl Command for TrimObjects {
    const ID: &'static str = "trim_objects";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Trim Objects",
            group: "Edit Objects",
            icon: "drawing/edit_objects/trim_objects.png",
            shortcut: "",
            form: Form::Apply,
        }
    }

    /// The boundary: the shape picked last, or the one chosen with Choose, with its group.
    fn references(doc: &Document, _p: &Params) -> Vec<EntityId> {
        doc.selection
            .references(1, End::Last)
            .first()
            .map_or_else(Vec::new, |&id| doc.group_members(id))
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let boundary = Self::references(doc, p);
        if boundary.is_empty() {
            return Err(CommandError::NothingSelected);
        }
        if boundary.iter().any(|id| !doc.vectors[id].closed) {
            return Err(CommandError::Failed(
                "the boundary (the shape picked last, or the one chosen with Choose) must be \
                 closed. Press Choose and click a closed vector"
                    .into(),
            ));
        }
        let tolerance = powerwhittle_core::polygon::TOLERANCE;
        let rings: Vec<Vec<Point>> = boundary
            .iter()
            .map(|id| doc.vectors[id].flatten(tolerance))
            .collect();
        let trimmed: Vec<EntityId> = doc
            .selection
            .iter()
            .copied()
            .filter(|id| !boundary.contains(id) && doc.editable(*id))
            .collect();
        if trimmed.is_empty() {
            return Err(CommandError::Failed(
                "pick the objects to trim, then last the boundary".into(),
            ));
        }
        let keep_inside = p.clear == Clear::OutsideBoundary;
        let mut removed = vec![];
        let mut added = vec![];
        for id in trimmed {
            let path = &doc.vectors[&id];
            let mut points = path.flatten(tolerance);
            if path.closed {
                points.push(points[0]);
            }
            let (mut parts, starts_on_cut) = pieces(&points, &rings);
            // a closed vector's first and last pieces are one, joined at its start, unless
            // its start is itself a cut
            if path.closed && parts.len() > 1 && !starts_on_cut {
                let first = parts.remove(0);
                parts
                    .last_mut()
                    .expect("several")
                    .extend(first.into_iter().skip(1));
            }
            // the middle of a piece's middle span says which side it lies on
            let middle = |part: &Vec<Point>| {
                let k = (part.len() - 2) / 2;
                part[k].lerp(part[k + 1], 0.5)
            };
            let uncut = parts.len() == 1;
            let kept: Vec<Vec<Point>> = parts
                .into_iter()
                .filter(|part| inside(&rings, middle(part)) == keep_inside)
                .collect();
            if uncut && kept.len() == 1 {
                continue; // nothing crossed and it stays whole
            }
            removed.push(id);
            let whole = kept.len() == 1 && path.closed && kept[0].first() == kept[0].last();
            for part in kept {
                added.push(if p.refit_curves_after_clipping {
                    fit(&part, whole, Fit::Beziers, tolerance, 30f64.to_radians())
                } else {
                    Path::polyline(&part, false)
                });
            }
        }
        if removed.is_empty() {
            let (side, other) = match p.clear {
                Clear::OutsideBoundary => ("outside", "Inside"),
                Clear::InsideBoundary => ("inside", "Outside"),
            };
            return Err(CommandError::Failed(format!(
                "nothing lies {side} the boundary to clear. Set Clear to {other} boundary, or \
                 pick a different boundary last"
            )));
        }
        Ok(Change::swap(doc, removed, added))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{document_with, square};

    /// A long line across a 20 mm square, the square picked last.
    fn crossed() -> Document {
        let line = Path::polyline(&[Point::new(-10.0, 10.0), Point::new(30.0, 10.0)], false);
        let mut doc = document_with(vec![line, square(0.0, 0.0, 20.0)]);
        let ids: Vec<_> = doc.vectors.keys().copied().collect();
        doc.selection = powerwhittle_core::selection::Selection::default();
        doc.selection.insert(ids[0]);
        doc.selection.insert(ids[1]);
        doc
    }

    powerwhittle_core::contract_tests!(TrimObjects, crossed);

    fn ends(doc: &Document) -> Vec<(f64, f64)> {
        doc.vectors
            .values()
            .filter(|v| !v.closed)
            .map(|v| (v.start.x, v.segments.last().unwrap().end().x))
            .collect()
    }

    #[test]
    fn clearing_outside_keeps_the_piece_in_the_boundary() {
        let mut doc = crossed();
        doc.apply(&TrimObjects::run(&doc, &Params::default()).unwrap())
            .unwrap();
        assert_eq!(ends(&doc), [(0.0, 20.0)]);
        assert_eq!(
            doc.vectors.values().filter(|v| v.closed).count(),
            1,
            "the boundary stays"
        );
    }

    #[test]
    fn clearing_inside_keeps_the_two_ends() {
        let mut doc = crossed();
        let p = Params {
            clear: Clear::InsideBoundary,
            refit_curves_after_clipping: false,
        };
        doc.apply(&TrimObjects::run(&doc, &p).unwrap()).unwrap();
        let mut got = ends(&doc);
        got.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(got, [(-10.0, 0.0), (20.0, 30.0)]);
    }

    #[test]
    fn nothing_to_clear_says_which_setting_to_change() {
        let inner = Path::polyline(&[Point::new(5.0, 10.0), Point::new(15.0, 10.0)], false);
        let doc = document_with(vec![inner, square(0.0, 0.0, 20.0)]);
        let err = TrimObjects::run(&doc, &Params::default())
            .unwrap_err()
            .to_string();
        assert!(!err.contains("Click"), "{err}");
        assert!(err.contains("outside the boundary"), "{err}");
        assert!(err.contains("Set Clear to Inside boundary"), "{err}");
    }

    /// The reported drawing: a rectangle with a circle centered on each edge's midpoint, the
    /// rectangle picked last. The top and bottom circles start (at their right-hand point)
    /// exactly on the rectangle's edge, and the side circles pass through its corners.
    fn rectangle_with_edge_circles() -> Document {
        let (w, h) = (166.0, 80.0);
        let circles = [
            Path::circle(Point::new(w / 2.0, h), 52.0),
            Path::circle(Point::new(w / 2.0, 0.0), 52.0),
            Path::circle(Point::new(0.0, h / 2.0), h / 2.0),
            Path::circle(Point::new(w, h / 2.0), h / 2.0),
        ];
        let rectangle = Path::polyline(
            &[
                Point::new(0.0, 0.0),
                Point::new(w, 0.0),
                Point::new(w, h),
                Point::new(0.0, h),
            ],
            true,
        );
        let mut paths = circles.to_vec();
        paths.push(rectangle);
        let doc = document_with(paths);
        let mut doc = doc;
        let ids: Vec<_> = doc.vectors.keys().copied().collect();
        doc.selection = powerwhittle_core::selection::Selection::default();
        for id in ids {
            doc.selection.insert(id);
        }
        doc
    }

    #[test]
    fn clearing_inside_trims_every_circle_on_the_rectangle_edges() {
        let mut doc = rectangle_with_edge_circles();
        // as reported: curves refitted after clipping, the default
        let p = Params {
            clear: Clear::InsideBoundary,
            ..Params::default()
        };
        doc.apply(&TrimObjects::run(&doc, &p).unwrap()).unwrap();
        let tolerance = powerwhittle_core::polygon::TOLERANCE;
        let arcs: Vec<Vec<Point>> = doc
            .vectors
            .values()
            .filter(|v| !v.closed)
            .map(|v| v.flatten(tolerance))
            .collect();
        assert_eq!(arcs.len(), 4, "one outer arc kept from each circle");
        for arc in &arcs {
            for q in arc {
                let strictly_inside =
                    q.x > 1e-6 && q.x < 166.0 - 1e-6 && q.y > 1e-6 && q.y < 80.0 - 1e-6;
                assert!(!strictly_inside, "{q:?} lies inside the rectangle");
            }
        }
        let highest = |a: &Vec<Point>| a.iter().map(|q| q.y).fold(f64::MIN, f64::max);
        let lowest = |a: &Vec<Point>| a.iter().map(|q| q.y).fold(f64::MAX, f64::min);
        assert!(
            arcs.iter().any(|a| highest(a) > 131.0),
            "the top circle's outer arc stays"
        );
        assert!(
            arcs.iter().any(|a| lowest(a) < -51.0),
            "the bottom circle's outer arc stays"
        );
        assert_eq!(
            doc.vectors.values().filter(|v| v.closed).count(),
            1,
            "only the rectangle stays closed"
        );
    }

    #[test]
    fn clearing_outside_keeps_each_circle_part_inside_the_rectangle() {
        let mut doc = rectangle_with_edge_circles();
        let p = Params {
            clear: Clear::OutsideBoundary,
            refit_curves_after_clipping: false,
        };
        doc.apply(&TrimObjects::run(&doc, &p).unwrap()).unwrap();
        let tolerance = powerwhittle_core::polygon::TOLERANCE;
        let arcs: Vec<Vec<Point>> = doc
            .vectors
            .values()
            .filter(|v| !v.closed)
            .map(|v| v.flatten(tolerance))
            .collect();
        assert_eq!(arcs.len(), 4, "one inner arc kept from each circle");
        for q in arcs.iter().flatten() {
            let outside = q.x < -1e-6 || q.x > 166.0 + 1e-6 || q.y < -1e-6 || q.y > 80.0 + 1e-6;
            assert!(!outside, "{q:?} lies outside the rectangle");
        }
    }

    #[test]
    fn the_boundary_must_be_closed_and_picked_last() {
        let mut doc = crossed();
        let ids: Vec<_> = doc.vectors.keys().copied().collect();
        doc.selection = powerwhittle_core::selection::Selection::default();
        doc.selection.insert(ids[1]);
        doc.selection.insert(ids[0]);
        assert!(TrimObjects::run(&doc, &Params::default()).is_err());
    }

    #[test]
    fn a_marked_shape_is_the_boundary_whatever_the_pick_order() {
        let mut doc = rectangle_with_edge_circles();
        // the rectangle picked first, as Select All may leave it, then marked
        let ids: Vec<_> = doc.selection.iter().copied().collect();
        let rectangle = *ids.last().unwrap();
        doc.selection = std::iter::once(rectangle)
            .chain(ids[..4].iter().copied())
            .collect();
        doc.selection.toggle_mark(rectangle);
        let p = Params {
            clear: Clear::InsideBoundary,
            refit_curves_after_clipping: false,
        };
        doc.apply(&TrimObjects::run(&doc, &p).unwrap()).unwrap();
        assert!(doc.vectors.contains_key(&rectangle), "the boundary stays");
        assert_eq!(doc.vectors.values().filter(|v| !v.closed).count(), 4);
    }

    #[test]
    fn its_reference_is_the_boundary_picked_last_or_marked() {
        let mut doc = rectangle_with_edge_circles();
        let ids: Vec<_> = doc.selection.iter().copied().collect();
        let p = Params::default();
        assert_eq!(TrimObjects::references(&doc, &p), [ids[4]]);
        doc.selection.toggle_mark(ids[0]);
        assert_eq!(TrimObjects::references(&doc, &p), [ids[0]]);
    }
}
