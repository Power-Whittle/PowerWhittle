//! Laying a design out: one generated tile (a depth map, 0 lowest to 1 highest) repeated
//! along the edges of closed shapes as a band, or across their inside as a fill, without
//! stretching it out of shape. A band takes whole repeats round each shape, its spacing
//! changed a little so the last meets the first; where an edge turns a sharp corner the
//! two runs meet on the corner's mitre.

#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::many_single_char_names,
    reason = "a picture's pixels (x and y, u and v along and across it) and a count of repeats"
)]

use powerwhittle_core::geometry::{Point, inside};

/// A design's depth map: `w` by `h` greys, rows from the top, 0 lowest to 1 highest.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub w: usize,
    pub h: usize,
    pub greys: Vec<f32>,
}

impl Tile {
    /// Its length over its height (a 4:1 band is 4).
    pub fn aspect(&self) -> f64 {
        self.w as f64 / self.h.max(1) as f64
    }

    /// The grey at `u` along (0 to 1, repeating) and `v` across (0 top to 1 bottom, held at
    /// the edges), blended between the four pixels around it.
    pub fn at(&self, u: f64, v: f64, wrap_v: bool) -> f64 {
        let x = u.rem_euclid(1.0) * self.w as f64 - 0.5;
        let y = if wrap_v {
            v.rem_euclid(1.0) * self.h as f64 - 0.5
        } else {
            (v.clamp(0.0, 1.0) * self.h as f64 - 0.5).clamp(0.0, (self.h - 1) as f64)
        };
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let px = |i: f64| (i as isize).rem_euclid(self.w as isize) as usize;
        let py = |j: f64| {
            if wrap_v {
                (j as isize).rem_euclid(self.h as isize) as usize
            } else {
                (j.max(0.0) as usize).min(self.h - 1)
            }
        };
        let g = |i: f64, j: f64| f64::from(self.greys[py(j) * self.w + px(i)]);
        let top = g(x0, y0) * (1.0 - fx) + g(x0 + 1.0, y0) * fx;
        let bottom = g(x0, y0 + 1.0) * (1.0 - fx) + g(x0 + 1.0, y0 + 1.0) * fx;
        top * (1.0 - fy) + bottom * fy
    }
}

/// Where the design goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// A band round the inside of each shape's edge
    Around,
    /// Repeated across the inside of the shapes
    Fill,
}

/// Which way the layout is mirrored about the middle of the shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Mirror {
    pub left_right: bool,
    pub top_bottom: bool,
}

/// One edge of a shape, with how far along its shape's edge it starts.
#[derive(Clone, Copy, Debug)]
struct Edge {
    a: Point,
    b: Point,
    /// Distance along the shape's edge to `a`.
    start: f64,
    /// Which shape it belongs to.
    ring: usize,
}

/// A layout of `tile` on `rings` (closed shapes, a ring inside another a hole), its band or
/// one repeat `width` across.
pub struct Layout<'a> {
    tile: &'a Tile,
    rings: &'a [Vec<Point>],
    edges: Vec<Edge>,
    /// Each shape's length of one repeat along its edge, so whole repeats go round it.
    repeat: Vec<f64>,
    width: f64,
    placement: Placement,
    mirror: Mirror,
    middle: Point,
    origin: Point,
}

impl<'a> Layout<'a> {
    pub fn new(
        tile: &'a Tile,
        rings: &'a [Vec<Point>],
        width: f64,
        placement: Placement,
        mirror: Mirror,
    ) -> Self {
        let mut edges = Vec::new();
        let mut repeat = Vec::new();
        let natural = width * tile.aspect();
        let (mut lo, mut hi) = (Point::splat(f64::INFINITY), Point::splat(f64::NEG_INFINITY));
        for (ring, points) in rings.iter().enumerate() {
            let mut start = 0.0;
            for (i, &a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                lo = lo.min(a);
                hi = hi.max(a);
                edges.push(Edge { a, b, start, ring });
                start += a.distance(b);
            }
            repeat.push(start / repeats(start, natural) as f64);
        }
        Self {
            tile,
            rings,
            edges,
            repeat,
            width,
            placement,
            mirror,
            middle: (lo + hi) / 2.0,
            origin: lo,
        }
    }

    /// How far one repeat's length is from the design's own, as a share (0.03 is 3% longer).
    pub fn worst_stretch(&self) -> f64 {
        let natural = self.width * self.tile.aspect();
        self.repeat
            .iter()
            .map(|r| (r / natural - 1.0).abs())
            .fold(0.0, f64::max)
    }

    /// The design's grey (0 to 1) at `p`, or `None` where it leaves the material alone.
    pub fn grey(&self, p: Point) -> Option<f64> {
        let mut p = p;
        if self.mirror.left_right && p.x > self.middle.x {
            p.x = 2.0 * self.middle.x - p.x;
        }
        if self.mirror.top_bottom && p.y > self.middle.y {
            p.y = 2.0 * self.middle.y - p.y;
        }
        if !inside(self.rings, p) {
            return None;
        }
        match self.placement {
            Placement::Fill => {
                let along = self.width * self.tile.aspect();
                let d = p - self.origin;
                // rows from the top of the design run down the job
                Some(self.tile.at(d.x / along, 1.0 - d.y / self.width, true))
            }
            Placement::Around => {
                let (edge, t, distance) = self.nearest(p)?;
                if distance > self.width {
                    return None;
                }
                let e = self.edges[edge];
                let along = e.start + t * e.a.distance(e.b);
                // the design's top row lies on the shape's edge
                Some(
                    self.tile
                        .at(along / self.repeat[e.ring], distance / self.width, false),
                )
            }
        }
    }

    /// The edge nearest `p`: its index, how far along it (0 to 1) and how far away.
    fn nearest(&self, p: Point) -> Option<(usize, f64, f64)> {
        let mut best: Option<(usize, f64, f64)> = None;
        for (i, e) in self.edges.iter().enumerate() {
            let d = e.b - e.a;
            let length2 = d.length_squared();
            let t = if length2 > 0.0 {
                ((p - e.a).dot(d) / length2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let gap = p.distance(e.a + d * t);
            if best.is_none_or(|(_, _, g)| gap < g) {
                best = Some((i, t, gap));
            }
        }
        best
    }
}

/// How many whole repeats of `natural` length go round an edge `length` long.
fn repeats(length: f64, natural: f64) -> usize {
    if natural <= 0.0 {
        return 1;
    }
    ((length / natural).round() as usize).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4:1 tile whose grey climbs left to right, 0 to nearly 1.
    fn ramp() -> Tile {
        let (w, h) = (40, 10);
        Tile {
            w,
            h,
            greys: (0..w * h).map(|i| (i % w) as f32 / w as f32).collect(),
        }
    }

    fn square(side: f64) -> Vec<Vec<Point>> {
        vec![vec![
            Point::new(0.0, 0.0),
            Point::new(side, 0.0),
            Point::new(side, side),
            Point::new(0.0, side),
        ]]
    }

    fn circle(r: f64, n: usize) -> Vec<Vec<Point>> {
        vec![
            (0..n)
                .map(|i| {
                    let a = i as f64 / n as f64 * std::f64::consts::TAU;
                    Point::new(r * a.cos(), r * a.sin())
                })
                .collect(),
        ]
    }

    #[test]
    fn a_band_lies_inside_the_edge_and_leaves_the_middle_alone() {
        let (tile, rings) = (ramp(), square(400.0));
        let lay = Layout::new(&tile, &rings, 40.0, Placement::Around, Mirror::default());
        assert!(lay.grey(Point::new(200.0, 20.0)).is_some(), "in the band");
        assert!(lay.grey(Point::new(200.0, 200.0)).is_none(), "the middle");
        assert!(
            lay.grey(Point::new(200.0, -5.0)).is_none(),
            "outside the shape"
        );
    }

    #[test]
    fn whole_repeats_go_round_with_little_stretch() {
        // a 40 mm band of a 4:1 design repeats every 160 mm; 1600 mm of edge takes 10
        let (tile, rings) = (ramp(), square(400.0));
        let lay = Layout::new(&tile, &rings, 40.0, Placement::Around, Mirror::default());
        assert!(lay.worst_stretch() < 1e-9);
        // a circle 1000 mm round takes 6 repeats of 166.7 mm: about 4% longer
        let ring = circle(1000.0 / std::f64::consts::TAU, 720);
        let lay = Layout::new(&tile, &ring, 40.0, Placement::Around, Mirror::default());
        let stretch = lay.worst_stretch();
        assert!(stretch > 0.0 && stretch < 0.05, "{stretch}");
    }

    #[test]
    fn the_band_repeats_along_the_edge() {
        let (tile, rings) = (ramp(), square(400.0));
        let lay = Layout::new(&tile, &rings, 40.0, Placement::Around, Mirror::default());
        // one repeat (160 mm) further along the bottom edge is the same grey
        let a = lay.grey(Point::new(100.0, 10.0)).unwrap();
        let b = lay.grey(Point::new(260.0, 10.0)).unwrap();
        assert!((a - b).abs() < 1e-6, "{a} {b}");
        // half a repeat on, it differs
        let c = lay.grey(Point::new(180.0, 10.0)).unwrap();
        assert!((a - c).abs() > 0.2, "{a} {c}");
    }

    #[test]
    fn a_fill_repeats_across_the_inside_and_stops_at_the_edge() {
        let (tile, rings) = (ramp(), square(400.0));
        let lay = Layout::new(&tile, &rings, 40.0, Placement::Fill, Mirror::default());
        let a = lay.grey(Point::new(50.0, 50.0)).unwrap();
        let b = lay.grey(Point::new(210.0, 90.0)).unwrap();
        assert!((a - b).abs() < 1e-6, "one repeat right and one up: {a} {b}");
        assert!(lay.grey(Point::new(450.0, 50.0)).is_none());
    }

    #[test]
    fn mirrored_layouts_match_their_other_half() {
        let (tile, rings) = (ramp(), square(400.0));
        let both = Mirror {
            left_right: true,
            top_bottom: true,
        };
        let lay = Layout::new(&tile, &rings, 40.0, Placement::Around, both);
        for p in [Point::new(30.0, 10.0), Point::new(10.0, 130.0)] {
            let a = lay.grey(p);
            assert_eq!(a, lay.grey(Point::new(400.0 - p.x, p.y)));
            assert_eq!(a, lay.grey(Point::new(p.x, 400.0 - p.y)));
            assert_eq!(a, lay.grey(Point::new(400.0 - p.x, 400.0 - p.y)));
        }
    }

    #[test]
    fn a_hole_is_left_alone() {
        let mut rings = square(400.0);
        rings.push(vec![
            Point::new(150.0, 150.0),
            Point::new(250.0, 150.0),
            Point::new(250.0, 250.0),
            Point::new(150.0, 250.0),
        ]);
        let tile = ramp();
        let lay = Layout::new(&tile, &rings, 40.0, Placement::Fill, Mirror::default());
        assert!(lay.grey(Point::new(200.0, 200.0)).is_none());
        assert!(lay.grey(Point::new(100.0, 100.0)).is_some());
    }
}
