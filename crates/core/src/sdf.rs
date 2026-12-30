//! Shapes made of signed distance fields: spheres, boxes, rods and rings joined with rounded
//! seams, read as heights from above so they carve like any other component.
//!
//! A distance field says, for any point, how far it is to the shape's surface (less than 0
//! inside). Joining two shapes is then a minimum, maximum or both of their distances, and a
//! smooth minimum rounds the seam where they meet over a blend radius. Every formula here is
//! the standard public one for its primitive [inf].

mod primitive;

pub use primitive::{Kind, Primitive};

use crate::component::{smooth_max, smooth_min};
use crate::geometry::{Point, Rect};
use glam::DVec3;

/// How a join puts its two shapes together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Both shapes
    Union,
    /// The first with the second taken out of it
    Subtract,
    /// Only where both are
    Intersect,
}

/// A tree of shapes: primitives at the leaves, joins and mirrors over them.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Shape(Primitive),
    /// Two shapes joined, the seam rounded over `blend` mm (0: sharp).
    Join {
        op: Op,
        blend: f64,
        a: Box<Node>,
        b: Box<Node>,
    },
    /// A shape and its mirror image across the line `x = at` (`across_x`) or `y = at`.
    Mirror {
        across_x: bool,
        at: f64,
        of: Box<Node>,
    },
}

/// An axis-aligned box in 3D: lowest and highest corners.
pub type Bounds = (DVec3, DVec3);

/// The most steps one ray takes down before giving up on a column.
const MOST_STEPS: usize = 1000;
/// How much of the distance each step trusts: smooth joins make the distance a little
/// optimistic, so a step goes a little less far than it says.
const SAFETY: f64 = 0.9;

impl Node {
    pub fn shape(p: Primitive) -> Self {
        Self::Shape(p)
    }

    pub fn join(op: Op, blend: f64, a: Self, b: Self) -> Self {
        Self::Join {
            op,
            blend: blend.max(0.0),
            a: Box::new(a),
            b: Box::new(b),
        }
    }

    /// The shape and its mirror image across the upright line `x = at`.
    pub fn mirror_x(at: f64, of: Self) -> Self {
        Self::Mirror {
            across_x: true,
            at,
            of: Box::new(of),
        }
    }

    /// The shape and its mirror image across the line `y = at`.
    pub fn mirror_y(at: f64, of: Self) -> Self {
        Self::Mirror {
            across_x: false,
            at,
            of: Box::new(of),
        }
    }

    /// How far `p` is from the surface: less than 0 inside.
    pub fn distance(&self, p: DVec3) -> f64 {
        self.column(Point::new(p.x, p.y)).distance(p.z)
    }

    /// A box the whole shape is inside; `None` when it is empty (an intersection that misses).
    pub fn bounds(&self) -> Option<Bounds> {
        match self {
            Self::Shape(p) => Some(p.bounds()),
            Self::Join { op, blend, a, b } => {
                let (a, b) = (a.bounds(), b.bounds());
                match op {
                    // a blend can fill in to `blend` beyond either shape
                    Op::Union => match (a, b) {
                        (Some(a), Some(b)) => {
                            let grow = DVec3::splat(*blend);
                            Some((a.0.min(b.0) - grow, a.1.max(b.1) + grow))
                        }
                        (one, None) | (None, one) => one,
                    },
                    Op::Subtract => a,
                    Op::Intersect => {
                        let ((a0, a1), (b0, b1)) = (a?, b?);
                        let (lo, hi) = (a0.max(b0), a1.min(b1));
                        (lo.cmple(hi).all()).then_some((lo, hi))
                    }
                }
            }
            Self::Mirror { across_x, at, of } => {
                let (lo, hi) = of.bounds()?;
                let (mut mlo, mut mhi) = (lo, hi);
                if *across_x {
                    (mlo.x, mhi.x) = (2.0 * at - hi.x, 2.0 * at - lo.x);
                } else {
                    (mlo.y, mhi.y) = (2.0 * at - hi.y, 2.0 * at - lo.y);
                }
                Some((lo.min(mlo), hi.max(mhi)))
            }
        }
    }

    /// The shape over one upright line through `xy`: everything that depends only on where
    /// the line is worked out once, so a ray down it costs little per step.
    fn column(&self, xy: Point) -> Column<'_> {
        match self {
            Self::Shape(p) => Column::Leaf(p.column(xy)),
            Self::Join { op, blend, a, b } => Column::Join {
                op: *op,
                blend: *blend,
                a: Box::new(a.column(xy)),
                b: Box::new(b.column(xy)),
            },
            Self::Mirror { across_x, at, of } => {
                let mirrored = if *across_x {
                    Point::new(2.0 * at - xy.x, xy.y)
                } else {
                    Point::new(xy.x, 2.0 * at - xy.y)
                };
                Column::Join {
                    op: Op::Union,
                    blend: 0.0,
                    a: Box::new(of.column(xy)),
                    b: Box::new(of.column(mirrored)),
                }
            }
        }
    }

    /// The shape's top over `xy`, seen from above: a ray marched straight down from over the
    /// shape until it is within `tolerance` mm of the surface. `None` where it misses.
    pub fn height_at(&self, xy: Point, tolerance: f64) -> Option<f64> {
        let (lo, hi) = self.bounds()?;
        if xy.x < lo.x || xy.y < lo.y || xy.x > hi.x || xy.y > hi.y {
            return None;
        }
        let tolerance = tolerance.max(1e-6);
        let column = self.column(xy);
        let mut z = hi.z + tolerance;
        let mut above = z;
        for _ in 0..MOST_STEPS {
            let d = column.distance(z);
            if d < tolerance {
                if d >= -tolerance {
                    return Some(z);
                }
                // stepped past the surface: halve back to it between the last point above
                // and this one
                let (mut out, mut inn) = (above, z);
                for _ in 0..40 {
                    let mid = f64::midpoint(out, inn);
                    if column.distance(mid) > 0.0 {
                        out = mid;
                    } else {
                        inn = mid;
                    }
                }
                return Some(out);
            }
            above = z;
            z -= (d * SAFETY).max(tolerance / 2.0);
            if z < lo.z - tolerance {
                return None;
            }
        }
        None
    }

    /// The flat area the shape covers, in job mm; `None` when it is empty.
    pub fn area(&self) -> Option<Rect> {
        let (lo, hi) = self.bounds()?;
        Some(Rect::new(Point::new(lo.x, lo.y), Point::new(hi.x, hi.y)))
    }

    /// The shape's heights above the board's top (Z 0) over its area in `cell`-mm squares,
    /// sampled at their centers (NaN where it misses, or lies under Z 0, inside the board):
    /// the area, the heights row by row from the bottom, and how many
    /// columns. Refused when it would take more than `most` cells.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a cell count, checked against `most`"
    )]
    pub fn heights(&self, cell: f64, most: usize) -> Result<(Rect, Vec<f64>, usize), String> {
        if cell <= 0.0 {
            return Err("set the cell size to more than 0".into());
        }
        let area = self.area().ok_or("the shapes do not overlap anywhere")?;
        let count = |length: f64| ((length / cell).ceil().max(1.0)) as usize;
        let (columns, rows) = (count(area.size().x), count(area.size().y));
        if columns.saturating_mul(rows) > most {
            return Err(format!(
                "the shape would take {} cells, more than {most}: make the cell size bigger",
                columns.saturating_mul(rows)
            ));
        }
        let tolerance = cell / 20.0;
        let heights = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| {
                let at = area.min + Point::new(column as f64 + 0.5, row as f64 + 0.5) * cell;
                // a part under the board's top is inside the board: nothing to carve
                self.height_at(at, tolerance)
                    .filter(|h| *h >= 0.0)
                    .unwrap_or(f64::NAN)
            })
            .collect();
        Ok((area, heights, columns))
    }
}

/// A [`Node`] over one upright line: a distance by height alone.
enum Column<'a> {
    Leaf(primitive::Column<'a>),
    Join {
        op: Op,
        blend: f64,
        a: Box<Column<'a>>,
        b: Box<Column<'a>>,
    },
}

impl Column<'_> {
    fn distance(&self, z: f64) -> f64 {
        match self {
            Self::Leaf(leaf) => leaf.distance(z),
            Self::Join { op, blend, a, b } => {
                let (a, b) = (a.distance(z), b.distance(z));
                match op {
                    Op::Union => smooth_min(a, b, *blend),
                    Op::Subtract => smooth_max(a, -b, *blend),
                    Op::Intersect => smooth_max(a, b, *blend),
                }
            }
        }
    }
}
