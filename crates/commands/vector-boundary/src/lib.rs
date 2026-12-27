//! Vector Boundary: closed boundaries round the selected vectors. Without a rubber band the
//! boundary follows the selected closed vectors' outsides
//! (overlapping ones as one, holes left out); a rubber band stretches round everything
//! selected, open vectors too. Either can be offset outwards or in.
//!
//! A boundary keeps the settings it was made with. Selecting boundaries and changing the
//! settings (with the form still open, or reopened later) offsets each boundary's own
//! outline as it is now by the difference: nothing is redrawn from the shapes it went round,
//! so a trimmed boundary stays trimmed.

use powerwhittle_core::document::{Document, MadeBy};
use powerwhittle_core::geometry::{Path, Point, winding};
use powerwhittle_core::polygon::{Corners, TOLERANCE, offset, union};
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct VectorBoundary;

/// Which way the boundary is offset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Grown out from the shapes
    #[default]
    Outside,
    /// Shrunk in from the shapes
    Inside,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Offset the boundary by the distance
    #[schemars(title = "Offset Boundary")]
    pub offset: bool,
    /// Out from the shapes, or in. A distance below zero goes the other way, so Inside
    /// −3 mm is Outside 3 mm
    #[serde(default)]
    #[schemars(extend("x-widget" = "row"))]
    pub side: Side,
    /// How far the boundary is offset; below zero, the other way
    #[schemars(extend("x-unit" = "mm"))]
    #[schemars(extend("x-dim" = "O", "x-diagram" = "diagrams/offset_distance.svg"))]
    pub distance: f64,
    /// Whether the grown boundary's corners are round or sharp
    #[schemars(extend("x-widget" = "row"))]
    pub corners: Corners,
    /// The boundary a rubber band stretched round the selection would make
    #[schemars(title = "Rubber Band Boundary")]
    pub rubber_band: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            offset: true,
            side: Side::Outside,
            distance: 5.0,
            corners: Corners::Round,
            rubber_band: false,
        }
    }
}

impl Command for VectorBoundary {
    const ID: &'static str = "vector_boundary";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Vector Boundary",
            group: "Create Vectors",
            icon: "drawing/create_vectors/vector_boundary.png",
            shortcut: "",
            form: Form::Create,
        }
    }

    /// On selected boundaries, the settings they were made with.
    fn initial_params(doc: &Document) -> Params {
        boundaries(doc)
            .and_then(|made| made.into_iter().next())
            .unwrap_or_default()
    }

    fn reopens(doc: &Document) -> bool {
        boundaries(doc).is_some()
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        if let Some(before) = boundaries(doc) {
            return Ok(reworked(doc, p, &before));
        }
        let selected: Vec<&Path> = doc.selection.iter().map(|id| &doc.vectors[id]).collect();
        if selected.is_empty() {
            return Err(CommandError::NothingSelected);
        }
        let shapes: Vec<Path> = if p.rubber_band {
            let points: Vec<Point> = selected.iter().flat_map(|v| v.flatten(TOLERANCE)).collect();
            vec![Path::polyline(&hull(points), true)]
        } else {
            let closed: Vec<Path> = selected
                .iter()
                .filter(|v| v.closed)
                .map(|v| (*v).clone())
                .collect();
            if closed.is_empty() {
                return Err(CommandError::Failed(
                    "select closed vectors, or tick Rubber Band Boundary for open ones".into(),
                ));
            }
            // the outsides only: holes run clockwise
            union(&closed)
                .into_iter()
                .filter(|o| winding(&o.flatten(TOLERANCE)) > 0.0)
                .collect()
        };
        let by = p.signed();
        let boundaries = if by == 0.0 {
            shapes
        } else {
            offset(&shapes, by, p.corners)
        };
        if boundaries.is_empty() {
            return Err(CommandError::Failed(
                "the shapes are too small to shrink that far. Try a smaller distance".into(),
            ));
        }
        let mut c = Change::builder(doc);
        let ids: Vec<_> = boundaries.into_iter().map(|b| c.add(b)).collect();
        for &id in &ids {
            c.set_made_by(id, Some(made_by(p)));
        }
        c.select(ids);
        Ok(c.finish())
    }
}

impl Params {
    /// How far out the boundary goes: below zero, in.
    fn signed(&self) -> f64 {
        if !self.offset {
            return 0.0;
        }
        match self.side {
            Side::Outside => self.distance,
            Side::Inside => -self.distance,
        }
    }
}

fn made_by(p: &Params) -> MadeBy {
    MadeBy {
        tool: VectorBoundary::ID.to_owned(),
        settings: serde_json::to_value(p).expect("settings serialize"),
    }
}

/// The settings each selected vector was made with, when every one is a boundary.
fn boundaries(doc: &Document) -> Option<Vec<Params>> {
    if doc.selection.is_empty() {
        return None;
    }
    doc.selection
        .iter()
        .map(|&id| {
            let made = doc.made_by(id).filter(|m| m.tool == VectorBoundary::ID)?;
            serde_json::from_value(made.settings.clone()).ok()
        })
        .collect()
}

/// The selected boundaries, made with `before`, each offset from its outline as it is now
/// by what `p` changes, and remembering `p`.
fn reworked(doc: &Document, p: &Params, before: &[Params]) -> Change {
    let mut c = Change::builder(doc);
    let ids: Vec<_> = doc.selection.iter().copied().collect();
    for (&id, was) in ids.iter().zip(before) {
        let path = &doc.vectors[&id];
        let by = p.signed() - was.signed();
        if by != 0.0 && path.closed {
            // a boundary shrunk to nothing is left as it was
            if let Some(moved) = offset(std::slice::from_ref(path), by, p.corners)
                .into_iter()
                .max_by(|a, b| a.bounds().size().x.total_cmp(&b.bounds().size().x))
            {
                c.replace(id, moved);
            }
        }
        c.set_made_by(id, Some(made_by(p)));
    }
    c.select(ids);
    c.finish()
}

/// The convex hull of `points`, counterclockwise (Andrew's monotone chain).
fn hull(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let turn = |o: Point, a: Point, b: Point| (a - o).perp_dot(b - o);
    let mut lower: Vec<Point> = vec![];
    for &p in &points {
        while lower.len() >= 2 && turn(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<Point> = vec![];
    for &p in points.iter().rev() {
        while upper.len() >= 2 && turn(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{document_with, rejection, run_on, square};

    fn bounds_of_new(doc: &Document, before: usize) -> Vec<powerwhittle_core::geometry::Rect> {
        doc.vectors
            .values()
            .skip(before)
            .map(Path::bounds)
            .collect()
    }

    powerwhittle_core::contract_tests!(VectorBoundary);

    #[test]
    fn overlapping_shapes_get_one_boundary_offset_outwards() {
        let mut doc = document_with(vec![square(0.0, 0.0, 10.0), square(5.0, 5.0, 10.0)]);
        run_on::<VectorBoundary>(
            &mut doc,
            &Params {
                distance: 2.0,
                ..Params::default()
            },
        );
        let made = bounds_of_new(&doc, 2);
        assert_eq!(made.len(), 1, "one boundary round both");
        let b = made[0];
        assert!(
            (b.min.x + 2.0).abs() < 0.05 && (b.max.x - 17.0).abs() < 0.05,
            "{b:?}"
        );
    }

    #[test]
    fn inside_shrinks_and_a_negative_distance_goes_the_other_way() {
        let inside = |distance| {
            let mut doc = document_with(vec![square(0.0, 0.0, 10.0)]);
            run_on::<VectorBoundary>(
                &mut doc,
                &Params {
                    side: Side::Inside,
                    distance,
                    ..Params::default()
                },
            );
            bounds_of_new(&doc, 1)[0]
        };
        let shrunk = inside(2.0);
        assert!((shrunk.min.x - 2.0).abs() < 0.05 && (shrunk.max.x - 8.0).abs() < 0.05);
        // inside −3 is outside 3
        let grown = inside(-3.0);
        assert!((grown.min.x + 3.0).abs() < 0.05 && (grown.max.x - 13.0).abs() < 0.05);
    }

    #[test]
    fn changing_the_settings_of_a_boundary_moves_that_boundary_and_makes_no_other() {
        let mut doc = document_with(vec![square(0.0, 0.0, 10.0)]);
        run_on::<VectorBoundary>(&mut doc, &Params::default());
        assert_eq!(doc.vectors.len(), 2);
        // the new boundary is selected: the form now works on it
        assert!(VectorBoundary::reopens(&doc));
        assert!((VectorBoundary::initial_params(&doc).distance - 5.0).abs() < 1e-9);
        run_on::<VectorBoundary>(
            &mut doc,
            &Params {
                distance: 2.0,
                ..Params::default()
            },
        );
        assert_eq!(doc.vectors.len(), 2, "no boundary of the boundary");
        let b = bounds_of_new(&doc, 1)[0];
        assert!(
            (b.min.x + 2.0).abs() < 0.05 && (b.max.x - 12.0).abs() < 0.05,
            "{b:?}"
        );
        assert!((VectorBoundary::initial_params(&doc).distance - 2.0).abs() < 1e-9);
    }

    #[test]
    fn a_rubber_band_spans_open_vectors_too() {
        let line = Path::polyline(&[Point::new(30.0, 0.0), Point::new(40.0, 20.0)], false);
        let mut doc = document_with(vec![square(0.0, 0.0, 10.0), line]);
        let p = Params {
            offset: false,
            rubber_band: true,
            ..Params::default()
        };
        run_on::<VectorBoundary>(&mut doc, &p);
        let made = bounds_of_new(&doc, 2);
        assert_eq!(made.len(), 1);
        assert_eq!(
            (made[0].min, made[0].max),
            (Point::ZERO, Point::new(40.0, 20.0))
        );
        assert_eq!(
            hull(vec![
                Point::ZERO,
                Point::new(1.0, 0.0),
                Point::new(0.5, 0.2),
                Point::new(0.0, 1.0)
            ])
            .len(),
            3
        );
    }

    #[test]
    fn open_vectors_alone_need_the_rubber_band() {
        let line = Path::polyline(&[Point::ZERO, Point::new(10.0, 0.0)], false);
        let doc = document_with(vec![line]);
        assert!(
            VectorBoundary::run(&doc, &Params::default())
                .unwrap_err()
                .to_string()
                .contains("Rubber Band")
        );
        assert!(
            !rejection::<VectorBoundary>(&Params::default()).is_empty(),
            "nothing selected"
        );
    }
}
