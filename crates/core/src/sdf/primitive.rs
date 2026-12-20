//! The primitive shapes and their distances, each the standard public formula [inf].

use super::Bounds;
use crate::geometry::Point;
use glam::{DVec2, DVec3};

/// Which primitive a shape is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A ball: `radius` round its centre
    Sphere,
    /// A box `width` by `depth` by `height`, its edges rounded over `round`
    RoundedBox,
    /// An upright rod: `radius` round, `height` tall, centred on its centre
    Cylinder,
    /// A rod lying along X with round ends: `width` long overall, `radius` round
    Capsule,
    /// A ring lying flat: `radius` to the middle of its tube, the tube `round` thick each way
    Torus,
    /// An upright cone: `radius` round at its base (at the centre's height), `height` to its
    /// point
    Cone,
    /// A closed outline raised `height` from the centre's height, its top edge rounded over
    /// `round`; the outline is relative to the centre
    Extrude,
}

/// One primitive shape, where it is and how big. Each kind reads only the sizes it needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Primitive {
    pub kind: Kind,
    /// Its middle (a cone's and an extrude's: the middle of its base), job mm.
    pub centre: DVec3,
    /// Turned about the upright line through its centre, degrees anticlockwise.
    pub turn: f64,
    pub radius: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub round: f64,
    /// An extrude's closed outline, relative to the centre.
    pub outline: Vec<Point>,
}

impl Primitive {
    /// A `kind` of shape at `centre` with starting sizes.
    pub fn new(kind: Kind, centre: DVec3) -> Self {
        Self {
            kind,
            centre,
            turn: 0.0,
            radius: 10.0,
            width: 20.0,
            depth: 20.0,
            height: 10.0,
            round: 1.0,
            outline: vec![],
        }
    }

    /// Its own box, before it is turned: lowest and highest corners about the centre.
    fn local_bounds(&self) -> Bounds {
        let (r, h) = (self.radius.max(0.0), self.height.max(0.0));
        let symmetric = |x: f64, y: f64, z: f64| (DVec3::new(-x, -y, -z), DVec3::new(x, y, z));
        match self.kind {
            Kind::Sphere => symmetric(r, r, r),
            Kind::RoundedBox => symmetric(self.width / 2.0, self.depth / 2.0, h / 2.0),
            Kind::Cylinder => symmetric(r, r, h / 2.0),
            Kind::Capsule => symmetric((self.width / 2.0).max(r), r, r),
            Kind::Torus => {
                let out = r + self.round.max(0.0);
                symmetric(out, out, self.round.max(0.0))
            }
            Kind::Cone => (DVec3::new(-r, -r, 0.0), DVec3::new(r, r, h)),
            Kind::Extrude => {
                let lo = self.outline.iter().copied().reduce(DVec2::min);
                let hi = self.outline.iter().copied().reduce(DVec2::max);
                match lo.zip(hi) {
                    Some((lo, hi)) => (lo.extend(0.0), hi.extend(h)),
                    None => (DVec3::ZERO, DVec3::ZERO),
                }
            }
        }
    }

    /// A box round the shape as placed, in job mm.
    pub fn bounds(&self) -> Bounds {
        let (lo, hi) = self.local_bounds();
        let (sin, cos) = self.turn.to_radians().sin_cos();
        let corners = [
            DVec2::new(lo.x, lo.y),
            DVec2::new(hi.x, lo.y),
            DVec2::new(hi.x, hi.y),
            DVec2::new(lo.x, hi.y),
        ]
        .map(|c| DVec2::new(c.x * cos - c.y * sin, c.x * sin + c.y * cos));
        let flat_lo = corners.iter().copied().fold(corners[0], DVec2::min);
        let flat_hi = corners.iter().copied().fold(corners[0], DVec2::max);
        (
            self.centre + flat_lo.extend(lo.z),
            self.centre + flat_hi.extend(hi.z),
        )
    }

    /// The shape over the upright line through `xy`.
    pub(super) fn column(&self, xy: Point) -> Column<'_> {
        let (sin, cos) = (-self.turn).to_radians().sin_cos();
        let d = xy - self.centre.truncate();
        let local = DVec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos);
        let flat = match self.kind {
            Kind::Extrude => polygon_distance(&self.outline, local),
            _ => 0.0,
        };
        Column {
            shape: self,
            local,
            flat,
        }
    }
}

/// A primitive over one upright line: its point there in the shape's own turned frame, and
/// an extrude's distance across its outline (the same all the way down).
pub(super) struct Column<'a> {
    shape: &'a Primitive,
    local: DVec2,
    flat: f64,
}

/// The distance of a point `(x, z)` from an upright box's 2D section `half` (extent each
/// way), negative inside: the standard box formula.
fn box_2d(p: DVec2, half: DVec2) -> f64 {
    let q = p.abs() - half;
    q.max(DVec2::ZERO).length() + q.max_element().min(0.0)
}

impl Column<'_> {
    #[expect(
        clippy::many_single_char_names,
        reason = "the standard formulas' own names"
    )]
    pub(super) fn distance(&self, z: f64) -> f64 {
        let s = self.shape;
        let (q, z) = (self.local, z - s.centre.z);
        let r = s.radius.max(0.0);
        match s.kind {
            Kind::Sphere => q.extend(z).length() - r,
            Kind::RoundedBox => {
                let half = DVec3::new(s.width, s.depth, s.height).max(DVec3::ZERO) / 2.0;
                let round = s.round.clamp(0.0, half.min_element());
                let p = q.extend(z).abs() - (half - DVec3::splat(round));
                p.max(DVec3::ZERO).length() + p.max_element().min(0.0) - round
            }
            Kind::Cylinder => box_2d(DVec2::new(q.length(), z), DVec2::new(r, s.height / 2.0)),
            Kind::Capsule => {
                let reach = (s.width / 2.0 - r).max(0.0);
                let along = q.x - q.x.clamp(-reach, reach);
                DVec3::new(along, q.y, z).length() - r
            }
            Kind::Torus => DVec2::new(q.length() - r, z).length() - s.round.max(0.0),
            Kind::Cone => cone(q.length(), z, r, s.height.max(0.0)),
            Kind::Extrude => {
                let h = s.height.max(0.0);
                let round = s.round.clamp(0.0, h / 2.0);
                let w = DVec2::new(self.flat + round, (z - h / 2.0).abs() - (h / 2.0 - round));
                w.max_element().min(0.0) + w.max(DVec2::ZERO).length() - round
            }
        }
    }
}

/// The distance from a point `rho` out from a cone's axis and `z` above its base, to a cone
/// `radius` round at the base and `height` tall: the nearer of its base and its slant, less
/// than 0 inside.
fn cone(rho: f64, z: f64, radius: f64, height: f64) -> f64 {
    let p = DVec2::new(rho, z);
    let (foot, tip) = (DVec2::new(radius, 0.0), DVec2::new(0.0, height));
    let nearest = segment_distance(p, DVec2::ZERO, foot).min(segment_distance(p, foot, tip));
    let inside = z >= 0.0 && z <= height && height > 0.0 && rho <= radius * (1.0 - z / height);
    if inside { -nearest } else { nearest }
}

fn segment_distance(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 {
        ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p - (a + ab * t)).length()
}

/// How far `p` is from the closed polygon `ring`, less than 0 inside (even-odd): the
/// nearest side, signed by a crossing count.
fn polygon_distance(ring: &[Point], p: Point) -> f64 {
    if ring.len() < 3 {
        return f64::INFINITY;
    }
    let mut nearest = f64::INFINITY;
    let mut inside = false;
    let mut j = ring.len() - 1;
    for i in 0..ring.len() {
        let (a, b) = (ring[j], ring[i]);
        nearest = nearest.min(segment_distance(p, a, b));
        if (b.y > p.y) != (a.y > p.y) && p.x < (a.x - b.x) * (p.y - b.y) / (a.y - b.y) + b.x {
            inside = !inside;
        }
        j = i;
    }
    if inside { -nearest } else { nearest }
}
