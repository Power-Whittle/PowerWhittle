//! Adaptive clearing: an area cleared with the bit's bite held near a target everywhere.
//!
//! The bit starts in a small spiral, then each short step it steers so the part of its
//! leading edge in uncut material stays at or under the angle a side cut `bite` wide would
//! take: in open areas it sweeps round in growing loops, in narrow ones it turns tight, and
//! in corners it takes the material in thin slices instead of cutting full width. When a cut
//! runs out of material it moves through space it has already cleared to the nearest place
//! with material left, back along its edge to where the edge begins, and carries on from
//! there: in a corner, one arc across it from wall to wall per bite. It never goes outside
//! `region`.
//!
//! The material is kept on a fine grid; the toolpath is the bit's center in the plane, the
//! same for every depth of a straight-walled cut. Our own code: the idea is the general one
//! (hold the engagement near a target), no other program's code was used.
//!
//! The engagement is worked out from how far each point round the bit is inside the cut
//! space, exactly near the edge of the cut (from where the bit was), so a loop does not
//! pick up the grid's square shape and pass it on, growing, to the next.

mod channels;

use crate::geometry::{Path, Point};
use crate::polygon::{self, Corners};
use crate::toolpath::cut_points;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// What to clear, with which bit.
#[derive(Clone, Copy, Debug)]
pub struct Clearing<'a> {
    /// Where the bit's center may go: closed regions, a path inside another a hole (an island).
    pub region: &'a [Path],
    /// Material already gone (cleared by an earlier, bigger bit, say): closed regions.
    pub cleared: &'a [Path],
    /// The bit's cutting radius.
    pub radius: f64,
    /// How wide a bite the bit takes, at the most, cutting along a wall: millimeters.
    pub bite: f64,
    /// Climb (the material on the bit's right as it goes) or conventional (on its left).
    pub climb: bool,
}

/// One piece of the clearing, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// Go down into uncut material here (the entry the toolpath chose: a plunge, a helix…)
    Enter(Point),
    /// Cut through these points, from where the last piece ended.
    Cut(Vec<Point>),
    /// Move through these points at the cutting depth: the space is already cleared.
    Link(Vec<Point>),
    /// Lift clear of the material, move above it, and go back down here into cleared space.
    Jump(Point),
}

/// The engagement, on the leading half of the bit's edge, a side cut `bite` wide takes, in
/// degrees, for a bit `radius` across its middle.
pub fn engagement_for(bite: f64, radius: f64) -> f64 {
    (1.0 - (bite / radius).clamp(0.0, 2.0)).acos().to_degrees()
}

/// The pieces that clear `c`: empty when there is nothing to clear.
///
/// Narrow channels are swept first, in loops wall to wall along them ([`channels`]); the
/// rest is cleared with the bit steering to hold its bite. Round islands a band is cleared
/// first, so the loops go round each island and grow out from it to the walls.
pub fn clear(c: &Clearing) -> Vec<Piece> {
    let islands: Vec<Path> = c
        .region
        .iter()
        .filter(|p| p.closed && turns_clockwise(p))
        .cloned()
        .collect();
    if islands.is_empty() {
        return clear_from(c, None);
    }
    // A band round the islands first, then the rest out from it: once the cut space closes
    // round an island the loops go round it and grow out to the walls. Started anywhere
    // else, the cut space met the island and the wall and left the uncut edge across the
    // gap between them, which took many short slices to sweep.
    let band = polygon::offset(&islands, ISLAND_BAND * c.radius, Corners::Round);
    // (each path filled whichever way it runs, so the islands are taken out again)
    let outlines: Vec<Path> = c
        .region
        .iter()
        .filter(|p| p.closed && !turns_clockwise(p))
        .cloned()
        .collect();
    let ring = polygon::regions(&polygon::difference(
        &polygon::intersection(&outlines, &band),
        &islands,
    ));
    let mut pieces = clear_from(
        &Clearing {
            region: &ring,
            ..*c
        },
        None,
    );
    let reach = polygon::offset(&islands, (ISLAND_BAND + 1.0) * c.radius, Corners::Round);
    let cleared: Vec<Path> = c.cleared.iter().cloned().chain(reach).collect();
    let at = last_cut(&pieces);
    pieces.extend(clear_from(
        &Clearing {
            cleared: &cleared,
            ..*c
        },
        at,
    ));
    pieces
}

/// How wide the band cleared round the islands first is, in bit radii of the bit's center
/// (so the cut is three radii wide): wide enough that the bit sweeps it in loops rather than
/// slicing a slot, no wider, as the loops out from it do the rest better.
const ISLAND_BAND: f64 = 1.0;

/// Whether a closed path runs clockwise: in [`polygon::regions`], a hole (an island).
fn turns_clockwise(path: &Path) -> bool {
    let points = cut_points(path);
    let twice_area: f64 = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    twice_area < 0.0
}

/// Where the last cut ended.
fn last_cut(pieces: &[Piece]) -> Option<Point> {
    pieces.iter().rev().find_map(|p| match p {
        Piece::Cut(points) => points.last().copied(),
        _ => None,
    })
}

/// [`clear`] without the islands' band: on from `from` (or where the sweeps end).
fn clear_from(c: &Clearing, from: Option<Point>) -> Vec<Piece> {
    crate::progress::stage("Adaptive: finding the narrow channels");
    crate::progress::note(LONGER);
    let (mut pieces, swept) = crate::progress::part(0, 4, || channels::sweeps(c));
    crate::progress::stage("Adaptive: clearing the wider areas");
    crate::progress::note(LONGER);
    let cleared: Vec<Path> = c.cleared.iter().cloned().chain(swept).collect();
    if let Some(mut work) = Work::new(&Clearing {
        cleared: &cleared,
        ..*c
    }) {
        // on from where the sweeps ended, through what they cleared
        work.run(last_cut(&pieces).or(from));
        pieces.extend(work.pieces);
    }
    pieces
}

/// What the progress window says while Adaptive works.
const LONGER: &str = "Adaptive works out every step of the bit, so some areas take longer \
                      than others: big open areas most of all.";

/// Most cells the material grid has: bigger areas get coarser cells.
const MOST_CELLS: f64 = 3.0e6;

/// How far back along the material's edge a new cut may start, in bit radii: far enough
/// to take a corner's edge from wall to wall.
const BACK_ALONG: f64 = 4.0;

/// Points round the bit's edge the engagement is measured at.
const EDGE: usize = 120;

/// A square grid of cells over the area worked on.
struct Grid {
    origin: Point,
    cell: f64,
    nx: usize,
    ny: usize,
}

impl Grid {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn new(min: Point, max: Point, cell: f64) -> Self {
        let nx = ((max.x - min.x) / cell).ceil() as usize + 1;
        let ny = ((max.y - min.y) / cell).ceil() as usize + 1;
        Self {
            origin: min,
            cell,
            nx,
            ny,
        }
    }

    fn len(&self) -> usize {
        self.nx * self.ny
    }

    /// The column and row of the cell `p` is in, which may be off the grid.
    #[expect(clippy::cast_possible_truncation)]
    fn at(&self, p: Point) -> (i64, i64) {
        let q = (p - self.origin) / self.cell;
        (q.x.round() as i64, q.y.round() as i64)
    }

    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation
    )]
    fn index(&self, (i, j): (i64, i64)) -> Option<usize> {
        (i >= 0 && j >= 0 && i < self.nx as i64 && j < self.ny as i64)
            .then(|| j as usize * self.nx + i as usize)
    }

    #[expect(clippy::cast_precision_loss)]
    fn centre(&self, k: usize) -> Point {
        self.origin + self.cell * Point::new((k % self.nx) as f64, (k / self.nx) as f64)
    }

    /// The cells whose centers are inside `rings` (a ring inside another is a hole).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn fill(&self, rings: &[Vec<Point>]) -> Vec<bool> {
        let mut cells = vec![false; self.len()];
        let mut xs = vec![];
        for j in 0..self.ny {
            let y = self.origin.y + self.cell * j as f64;
            xs.clear();
            for ring in rings {
                for (n, &a) in ring.iter().enumerate() {
                    let b = ring[(n + 1) % ring.len()];
                    if (a.y > y) != (b.y > y) {
                        xs.push(a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y));
                    }
                }
            }
            xs.sort_by(f64::total_cmp);
            for pair in xs.as_chunks::<2>().0 {
                let from = ((pair[0] - self.origin.x) / self.cell).ceil().max(0.0) as usize;
                let to = ((pair[1] - self.origin.x) / self.cell).floor();
                if to < 0.0 {
                    continue;
                }
                let to = (to as usize).min(self.nx - 1);
                for i in from..=to {
                    cells[j * self.nx + i] = true;
                }
            }
        }
        cells
    }

    /// For each cell, the offset in cells to the nearest cell where `site` is set, or `None`
    /// when no cell is (two sweeps passing nearest offsets on: within a fraction of a cell).
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation
    )]
    fn nearest(&self, site: &[bool]) -> Vec<Option<(i32, i32)>> {
        let (nx, ny) = (self.nx as i64, self.ny as i64);
        let mut near: Vec<Option<(i32, i32)>> = site.iter().map(|&s| s.then_some((0, 0))).collect();
        let d2 = |o: (i32, i32)| i64::from(o.0).pow(2) + i64::from(o.1).pow(2);
        let look = |near: &mut Vec<Option<(i32, i32)>>, i: i64, j: i64, di: i64, dj: i64| {
            let (a, b) = (i + di, j + dj);
            if a < 0 || b < 0 || a >= nx || b >= ny {
                return;
            }
            let Some(o) = near[(b * nx + a) as usize] else {
                return;
            };
            #[expect(clippy::cast_possible_truncation)]
            let o = (o.0 + di as i32, o.1 + dj as i32);
            let here = &mut near[(j * nx + i) as usize];
            if here.is_none_or(|h| d2(o) < d2(h)) {
                *here = Some(o);
            }
        };
        for j in 0..ny {
            for i in 0..nx {
                for (di, dj) in [(-1, 0), (-1, -1), (0, -1), (1, -1)] {
                    look(&mut near, i, j, di, dj);
                }
            }
            for i in (0..nx).rev() {
                look(&mut near, i, j, 1, 0);
            }
        }
        for j in (0..ny).rev() {
            for i in (0..nx).rev() {
                for (di, dj) in [(1, 0), (1, 1), (0, 1), (-1, 1)] {
                    look(&mut near, i, j, di, dj);
                }
            }
            for i in 0..nx {
                look(&mut near, i, j, -1, 0);
            }
        }
        near
    }
}

/// Cells to a side of a block of the grid.
const BLOCK: usize = 8;

/// The grid in square blocks, with how many cells of material each has.
struct Blocks {
    nx: usize,
    count: Vec<u32>,
}

impl Blocks {
    fn new(grid: &Grid, material: &[bool]) -> Self {
        let nx = grid.nx.div_ceil(BLOCK);
        let ny = grid.ny.div_ceil(BLOCK);
        let mut count = vec![0; nx * ny];
        for (k, _) in material.iter().enumerate().filter(|(_, m)| **m) {
            count[(k / grid.nx / BLOCK) * nx + (k % grid.nx) / BLOCK] += 1;
        }
        Self { nx, count }
    }

    /// Cell `k`'s material is cut.
    fn take(&mut self, grid: &Grid, k: usize) {
        self.count[(k / grid.nx / BLOCK) * self.nx + (k % grid.nx) / BLOCK] -= 1;
    }
}

/// The clearing as it goes.
struct Work {
    grid: Grid,
    /// Uncut material.
    material: Vec<bool>,
    /// How far each cell is inside the cleared space (mm), from the cuts so far; less
    /// than 0 in uncut material. Only near the edge of the cut is it a true distance.
    depth: Vec<f32>,
    /// For each cell, where the bit's center was for the cut that went deepest past it:
    /// so how far a place is inside the cut is worked out exactly near the edge of the
    /// cut, not read between cells, whose error has the grid's square shape.
    cut_from_here: Vec<Option<[f32; 2]>>,
    /// Where the bit's center may go.
    allowed: Vec<bool>,
    /// The cells within the bit's radius of its center, as offsets.
    disk: Vec<(i64, i64)>,
    /// The cells past the bit's edge and within a bite of it, as offsets: material there
    /// is what a cut from a place can take.
    ring: Vec<(i64, i64)>,
    /// Points round the leading half of the bit's edge, from a quarter turn one side of
    /// its heading to a quarter turn the other, as unit vectors with the heading along x.
    edge: Vec<Point>,
    radius: f64,
    bite: f64,
    /// The engagement held to, in degrees.
    target: f64,
    step: f64,
    climb: bool,
    /// Places a cut was tried from and went nowhere.
    tried: Vec<bool>,
    /// How many cells of material each block of the grid has, to skip the empty ones.
    blocks: Blocks,
    /// Cells of material at the start, and left now: how far the clearing has got.
    material_at_start: usize,
    material_left: usize,
    /// What [`Work::next_from`] has worked out this time round (its round's number per
    /// cell, then what it found): the material changes between rounds.
    round: u32,
    nearest_seen: Vec<u32>,
    nearest_found: Vec<Option<(i32, i32)>>,
    route_seen: Vec<u32>,
    route_from: Vec<usize>,
    pieces: Vec<Piece>,
}

impl Work {
    #[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    fn new(c: &Clearing) -> Option<Self> {
        let rings = |paths: &[Path]| -> Vec<Vec<Point>> {
            paths
                .iter()
                .filter(|p| p.closed)
                .map(cut_points)
                .filter(|r| r.len() > 2)
                .collect()
        };
        let reach = polygon::offset_regions(c.region, c.radius, Corners::Round);
        let reach_rings = rings(&reach);
        let points = reach_rings.iter().flatten();
        let (min, max) = points.fold(
            (Point::splat(f64::MAX), Point::splat(f64::MIN)),
            |(lo, hi), &p| (lo.min(p), hi.max(p)),
        );
        if min.x > max.x || c.radius <= 0.0 || c.bite <= 0.0 {
            return None;
        }
        let size = max - min;
        let cell = (c.radius / 20.0).max((size.x * size.y / MOST_CELLS).sqrt());
        let grid = Grid::new(
            min - Point::splat(2.0 * cell),
            max + Point::splat(2.0 * cell),
            cell,
        );
        // a cell short of the region's edge, so a center in an allowed cell is in the region;
        // the material is what the bit reaches from there (the wall's own pass takes the rest)
        let allowed_region = polygon::offset_regions(c.region, -cell, Corners::Round);
        let allowed = grid.fill(&rings(&allowed_region));
        let reachable = polygon::offset_regions(&allowed_region, c.radius, Corners::Round);
        let mut material = grid.fill(&rings(&reachable));
        for (m, gone) in material.iter_mut().zip(grid.fill(&rings(c.cleared))) {
            *m &= !gone;
        }
        // the cells that may be under the bit, wherever in its cell its center is
        let k = (c.radius / cell).ceil() as i64 + 1;
        let disk = (-k..=k)
            .flat_map(|j| (-k..=k).map(move |i| (i, j)))
            .filter(|&(i, j)| ((i * i + j * j) as f64).sqrt() * cell <= c.radius + cell)
            .collect();
        let bite = c.bite.min(c.radius);
        let out = ((c.radius + bite) / cell).ceil() as i64;
        let ring = (-out..=out)
            .flat_map(|j| (-out..=out).map(move |i| (i, j)))
            .filter(|&(i, j)| {
                let d = ((i * i + j * j) as f64).sqrt() * cell;
                d > c.radius - cell && d <= c.radius + bite
            })
            .collect();
        let edge = (0..=EDGE / 2)
            .map(|n| Point::from_angle(PI * n as f64 / (EDGE / 2) as f64 - FRAC_PI_2))
            .collect();
        let blocks = Blocks::new(&grid, &material);
        let material_at_start = material.iter().filter(|&&m| m).count();
        Some(Self {
            material_at_start,
            material_left: material_at_start,
            tried: vec![false; grid.len()],
            blocks,
            round: 0,
            nearest_seen: vec![0; grid.len()],
            nearest_found: vec![None; grid.len()],
            route_seen: vec![0; grid.len()],
            route_from: vec![0; grid.len()],
            cut_from_here: vec![None; grid.len()],
            grid,
            #[expect(clippy::cast_possible_truncation)]
            depth: material
                .iter()
                .map(|&m| if m { -cell as f32 } else { cell as f32 })
                .collect(),
            material,
            allowed,
            disk,
            ring,
            edge,
            radius: c.radius,
            bite,
            // worked out exactly near the cut's edge, the engagement is close enough to hold
            // the target itself
            target: engagement_for(bite, c.radius),
            step: (c.radius / 10.0).max(cell),
            climb: c.climb,
            pieces: vec![],
        })
    }

    fn is(&self, cells: &[bool], p: Point) -> bool {
        self.grid.index(self.grid.at(p)).is_some_and(|k| cells[k])
    }

    fn may_go(&self, p: Point) -> bool {
        self.is(&self.allowed, p)
    }

    /// Degrees of the bit's edge, on the half leading towards `heading`, in uncut material
    /// with the bit's center at `p`; more than any engagement when `p` is out of bounds.
    ///
    /// Read from how far each point round the edge is inside the cleared space, between
    /// the cells, and where the edge crosses from cleared to uncut found between the
    /// points: so the engagement changes smoothly as the bit moves, the same whichever
    /// way it goes across the grid. Counting whole cells instead gave a loop a slight
    /// square wobble (the grid's), which the next loop copied, and so on out, growing.
    #[expect(clippy::cast_precision_loss)]
    fn engagement(&self, p: Point, heading: Point) -> f64 {
        if !self.may_go(p) {
            return f64::INFINITY;
        }
        // just inside its edge: the edge's own sides run along what it has just cut
        let r = self.radius - 0.5 * self.grid.cell;
        let depths: Vec<f64> = self
            .edge
            .iter()
            .map(|e| self.cleared_by(p + r * heading.rotate(*e)))
            .collect();
        let in_material: f64 = depths
            .windows(2)
            .map(|w| match (w[0] < 0.0, w[1] < 0.0) {
                (true, true) => 1.0,
                (false, false) => 0.0,
                // the share of the way between them that is uncut
                _ => -w[0].min(w[1]) / (w[0] - w[1]).abs(),
            })
            .sum();
        in_material * 180.0 / (self.edge.len() - 1) as f64
    }

    /// How far `q` is inside the cleared space (mm; less than 0 in uncut material).
    ///
    /// Near the edge of the cut, worked out exactly from where the bit was for the cuts
    /// that went deepest past the four cells round `q`: read between the cells instead, it
    /// comes out short across a round edge, most on the diagonals, and that square error
    /// is what grew into waves. Elsewhere (in uncut material, or space cleared before),
    /// read between the four cells.
    #[expect(clippy::cast_possible_truncation, clippy::many_single_char_names)]
    fn cleared_by(&self, q: Point) -> f64 {
        let g = (q - self.grid.origin) / self.grid.cell;
        let (i, j) = (g.x.floor(), g.y.floor());
        let (fx, fy) = (g.x - i, g.y - j);
        let (i, j) = (i as i64, j as i64);
        let corners = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
        let mut exact = f64::NEG_INFINITY;
        let mut all = true;
        for c in corners {
            match self.grid.index(c).and_then(|k| self.cut_from_here[k]) {
                Some([x, y]) => {
                    let by = Point::new(f64::from(x), f64::from(y));
                    exact = exact.max(self.radius - q.distance(by));
                }
                None => all = false,
            }
        }
        if all {
            return exact;
        }
        let cell = self.grid.cell;
        let d = |c: (i64, i64)| {
            self.grid
                .index(c)
                .map_or(cell, |k| f64::from(self.depth[k]))
        };
        let between = (d(corners[0]) * (1.0 - fx) + d(corners[1]) * fx) * (1.0 - fy)
            + (d(corners[2]) * (1.0 - fx) + d(corners[3]) * fx) * fy;
        exact.max(between)
    }

    /// The engagement moving to `p` heading `heading`, but no more than the target when the
    /// material taken is no more than a side cut's: head on into a thin sliver (in a
    /// corner) the edge touches a lot of material but takes very little.
    #[expect(clippy::cast_precision_loss)]
    fn load(&self, p: Point, heading: Point) -> f64 {
        let angle = self.engagement(p, heading);
        if angle <= self.target || angle.is_infinite() {
            return angle;
        }
        let taken =
            self.under(p).filter(|&k| self.material[k]).count() as f64 * self.grid.cell.powi(2);
        if taken <= self.bite * self.step {
            self.target
        } else {
            angle
        }
    }

    /// How many cells of material a cut from `p` could take.
    fn in_reach(&self, p: Point) -> usize {
        let (ci, cj) = self.grid.at(p);
        self.ring
            .iter()
            .filter(|&&(i, j)| {
                self.grid
                    .index((ci + i, cj + j))
                    .is_some_and(|k| self.material[k])
            })
            .count()
    }

    /// The bit's center moves to `p`: the material under it is gone. How many cells were.
    fn cut_at(&mut self, p: Point) -> usize {
        let (ci, cj) = self.grid.at(p);
        for &(i, j) in &self.disk {
            if let Some(k) = self.grid.index((ci + i, cj + j)) {
                #[expect(clippy::cast_possible_truncation)]
                let d = (self.radius - self.grid.centre(k).distance(p)) as f32;
                if d > self.depth[k] {
                    self.depth[k] = d;
                    #[expect(clippy::cast_possible_truncation)]
                    let by = [p.x as f32, p.y as f32];
                    self.cut_from_here[k] = Some(by);
                }
            }
        }
        let under: Vec<usize> = self.under(p).collect();
        let mut gone = 0;
        for k in under {
            if self.material[k] {
                self.material[k] = false;
                self.blocks.take(&self.grid, k);
                self.material_left -= 1;
                gone += 1;
            }
        }
        gone
    }

    /// The offset from cell `k` to the nearest cell of material, if any is within the bit's
    /// radius and a bite of it (as far as [`Work::next_from`] looks): worked out when first
    /// asked for in a round, from the blocks with material in them.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss
    )]
    fn nearest_material(&mut self, k: usize) -> Option<(i32, i32)> {
        if self.nearest_seen[k] == self.round {
            return self.nearest_found[k];
        }
        let nx = self.grid.nx as i64;
        let (ci, cj) = ((k % self.grid.nx) as i64, (k / self.grid.nx) as i64);
        let reach = ((self.radius + self.bite) / self.grid.cell).ceil() as i64 + 1;
        let mut best: Option<(i64, (i32, i32))> = None;
        let b = BLOCK as i64;
        let (bi0, bi1) = ((ci - reach).max(0) / b, (ci + reach).min(nx - 1) / b);
        let ny = self.grid.ny as i64;
        let (bj0, bj1) = ((cj - reach).max(0) / b, (cj + reach).min(ny - 1) / b);
        for bj in bj0..=bj1 {
            for bi in bi0..=bi1 {
                if self.blocks.count[(bj as usize) * self.blocks.nx + bi as usize] == 0 {
                    continue;
                }
                for j in (bj * b)..((bj + 1) * b).min(ny) {
                    for i in (bi * b)..((bi + 1) * b).min(nx) {
                        let (di, dj) = (i - ci, j - cj);
                        let d2 = di * di + dj * dj;
                        if d2 <= reach * reach
                            && best.is_none_or(|(d, _)| d2 < d)
                            && self.material[(j * nx + i) as usize]
                        {
                            best = Some((d2, (di as i32, dj as i32)));
                        }
                    }
                }
            }
        }
        let found = best.map(|(_, o)| o);
        self.nearest_seen[k] = self.round;
        self.nearest_found[k] = found;
        found
    }

    /// How far cell `k` is from the nearest material, if it is within reach.
    fn gap(&mut self, k: usize) -> Option<f64> {
        self.nearest_material(k)
            .map(|(a, b)| f64::from(a).hypot(f64::from(b)) * self.grid.cell)
    }

    /// Whether the bit fits at cell `k` clear of the material.
    fn free(&mut self, k: usize) -> bool {
        let fits = self.radius - 0.5 * self.grid.cell;
        self.allowed[k] && self.gap(k).is_none_or(|g| g >= fits)
    }

    /// The cells whose middles are under the bit with its center at `p`.
    fn under(&self, p: Point) -> impl Iterator<Item = usize> + '_ {
        let (ci, cj) = self.grid.at(p);
        let r2 = self.radius * self.radius;
        self.disk.iter().filter_map(move |&(i, j)| {
            let k = self.grid.index((ci + i, cj + j))?;
            (self.grid.centre(k).distance_squared(p) <= r2).then_some(k)
        })
    }

    /// Fewest cells of material a cut from a place must take for it to be worth going
    /// there: more than a scallop's worth.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn enough(&self) -> usize {
        (0.5 * self.bite * self.step / self.grid.cell.powi(2)).max(2.0) as usize
    }

    /// `heading` turned `by` radians away from the material side.
    fn turned(&self, heading: Point, by: f64) -> Point {
        let by = if self.climb { by } else { -by };
        Point::from_angle(by).rotate(heading)
    }

    /// Clears what is left, from `at` (where the bit is, at depth in cleared space) or, with
    /// no place, from a new start.
    fn run(&mut self, mut at: Option<Point>) {
        // ponytail: a cap on the work, should the clearing ever fail to make progress
        let most = self.grid.len() * 4;
        let mut reported = 0.0;
        for _ in 0..most {
            // the bar: a quarter for the sweeps, the rest as the material goes
            #[expect(clippy::cast_precision_loss, reason = "a fraction for a progress bar")]
            let done = 1.0 - self.material_left as f64 / self.material_at_start.max(1) as f64;
            if done - reported >= 0.005 {
                reported = done;
                crate::progress::report(0.25 + 0.75 * done);
            }
            if crate::progress::cancelled() {
                break;
            }
            let start = match at.and_then(|p| self.next_from(p)) {
                Some(start) => Some(start),
                None => self.enter(),
            };
            let Some((from, heading)) = start else {
                break;
            };
            let (cut, taken) = self.cut_from(from, heading);
            if cut.len() < 2 || taken < self.enough() {
                let (ci, cj) = self.grid.at(from);
                for &(i, j) in &self.disk {
                    if let Some(k) = self.grid.index((ci + i / 2, cj + j / 2)) {
                        self.tried[k] = true;
                    }
                }
                if cut.len() >= 2 {
                    at = cut.last().copied();
                    self.pieces.push(Piece::Cut(cut));
                } else {
                    at = Some(from);
                }
                continue;
            }
            at = cut.last().copied();
            self.pieces.push(Piece::Cut(cut));
        }
        // drop moves that end the clearing going nowhere
        while matches!(self.pieces.last(), Some(Piece::Link(_) | Piece::Jump(_))) {
            self.pieces.pop();
        }
    }

    /// A new start in uncut material: the place in it furthest from the region's edge, with a
    /// spiral out from it, and where the spiral ends and which way it is going.
    fn enter(&mut self) -> Option<(Point, Point)> {
        // the place deepest in uncut material: furthest from anything cut or out of reach
        let open: Vec<bool> = self.material.iter().map(|&m| !m).collect();
        let open = self.grid.nearest(&open);
        let d2 = |o: Option<(i32, i32)>| {
            o.map_or(i64::MAX, |(a, b)| i64::from(a).pow(2) + i64::from(b).pow(2))
        };
        let (k, depth) = (0..self.grid.len())
            .filter(|&k| self.allowed[k] && self.material[k] && !self.tried[k])
            .map(|k| (k, d2(open[k])))
            .max_by_key(|&(_, d)| d)?;
        // nothing left but slivers thinner than a bite
        #[expect(clippy::cast_precision_loss)]
        if (depth as f64).sqrt() * self.grid.cell < self.bite {
            return None;
        }
        let centre = self.grid.centre(k);
        self.pieces.push(Piece::Enter(centre));
        let _ = self.cut_at(centre);
        // out in a spiral, a bite further each turn, until the bit has room to steer
        let mut spiral = vec![centre];
        let ccw = self.climb; // material outside, on the right of an counterclockwise turn
        let mut angle: f64 = 0.0;
        loop {
            let reach = self.bite * angle / TAU;
            if reach >= self.radius {
                break;
            }
            angle += (self.step / reach.max(self.step)).min(PI / 8.0);
            let reach = self.bite * angle / TAU;
            let a = if ccw { angle } else { -angle };
            let p = centre + reach * Point::from_angle(a);
            if !self.may_go(p) {
                break;
            }
            let _ = self.cut_at(p);
            spiral.push(p);
        }
        let n = spiral.len();
        let heading = if n > 1 {
            (spiral[n - 1] - spiral[n - 2]).normalize_or(Point::X)
        } else {
            Point::X
        };
        let end = spiral[n - 1];
        if n > 1 {
            self.pieces.push(Piece::Cut(spiral));
        }
        Some((end, heading))
    }

    /// The bit's path from `from`, heading `heading`, steering to hold the engagement at the
    /// target, until it has gone a while without cutting or cannot go on.
    #[expect(clippy::cast_precision_loss)]
    fn cut_from(&mut self, from: Point, mut heading: Point) -> (Vec<Point>, usize) {
        let mut path = vec![from];
        let mut taken = 0;
        let mut idle = 0usize;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let most_idle = (PI * self.radius / self.step).ceil() as usize;
        let mut at = from;
        let mut last_cut = 1;
        loop {
            let try_turn = |w: &Self, a: f64| {
                let d = w.turned(heading, a);
                (w.load(at + w.step * d, d), d)
            };
            // from hard towards the material side round to back the way it came: the first
            // turn that holds the engagement, refined against the one before it
            // (turning towards the material no tighter than half the bit's radius, so with
            // nothing to cut it curves round to find some instead of spinning on the spot)
            let turns = 24;
            let tightest = (self.step / (0.5 * self.radius)).min(FRAC_PI_2);
            let turn = |n: usize| -tightest + (PI + tightest) * n as f64 / turns as f64;
            let Some(n) = (0..=turns).find(|&n| try_turn(self, turn(n)).0 <= self.target) else {
                break;
            };
            let a = if n == 0 {
                turn(0)
            } else {
                let (mut ok, mut over) = (turn(n), turn(n - 1));
                for _ in 0..8 {
                    let mid = f64::midpoint(ok, over);
                    if try_turn(self, mid).0 <= self.target {
                        ok = mid;
                    } else {
                        over = mid;
                    }
                }
                ok
            };
            let d = self.turned(heading, a);
            at += self.step * d;
            heading = d;
            let gone = self.cut_at(at);
            taken += gone;
            path.push(at);
            // cutting only when material actually goes: a step that just grazes is idle
            if gone > 0 {
                idle = 0;
                last_cut = path.len();
            } else {
                idle += 1;
                if idle > most_idle {
                    break;
                }
            }
            if path.len() > self.grid.len() {
                break;
            }
        }
        path.truncate(last_cut);
        (path, taken)
    }

    /// The next place to cut from after a cut ending at `at`: the nearest place, going
    /// through cleared space, where the bit fits with material in reach, and the move there
    /// at depth; with no way through, the nearest place at all and a jump to it.
    #[expect(clippy::many_single_char_names)]
    fn next_from(&mut self, at: Point) -> Option<(Point, Point)> {
        // a new round: what was worked out last time is out of date
        self.round = self.round.wrapping_add(1).max(1);
        let enough = self.enough();
        let place = |w: &mut Self, k: usize| -> bool {
            if w.tried[k] || !w.gap(k).is_some_and(|g| g <= w.radius + w.bite) {
                return false;
            }
            // enough material in reach to make a cut worth it: not just a scallop
            let worth = w.in_reach(w.grid.centre(k)) >= enough;
            if !worth {
                w.tried[k] = true;
            }
            worth
        };
        // out through the cleared space, nearest first
        let route = self.grid.index(self.grid.at(at)).and_then(|start| {
            let round = self.round;
            self.route_seen[start] = round;
            self.route_from[start] = start;
            let mut queue = std::collections::VecDeque::from([start]);
            let (nx, ny) = (self.grid.nx, self.grid.ny);
            while let Some(k) = queue.pop_front() {
                if k != start && place(self, k) {
                    let mut cells = vec![k];
                    while *cells.last().expect("a cell") != start {
                        cells.push(self.route_from[*cells.last().expect("a cell")]);
                    }
                    cells.reverse();
                    return Some(cells);
                }
                let (i, j) = (k % nx, k / nx);
                for (di, dj) in [
                    (1, 0),
                    (0, 1),
                    (-1, 0),
                    (0, -1),
                    (1, 1),
                    (-1, 1),
                    (1, -1),
                    (-1, -1),
                ] {
                    let (a, b) = (i.wrapping_add_signed(di), j.wrapping_add_signed(dj));
                    if a < nx && b < ny {
                        let n = b * nx + a;
                        if self.route_seen[n] != round && self.free(n) {
                            self.route_seen[n] = round;
                            self.route_from[n] = k;
                            queue.push_back(n);
                        }
                    }
                }
            }
            None
        });
        let (to, piece) = if let Some(cells) = route {
            let mut points: Vec<Point> = std::iter::once(at)
                .chain(cells[1..].iter().map(|&k| self.grid.centre(k)))
                .collect();
            // on, back along the material's edge to where it starts, so the cut takes all of it
            let end = *points.last().expect("a place");
            points.extend(self.back_along(end));
            // the route as few straight moves as stay in the clear
            let mut way = vec![at];
            let mut i = 0;
            while i + 1 < points.len() {
                let mut j = points.len() - 1;
                while j > i + 1 && !self.clear_between(points[i], points[j]) {
                    j -= 1;
                }
                way.push(points[j]);
                i = j;
            }
            (*way.last().expect("a place"), Piece::Link(way))
        } else {
            // nowhere reachable at depth: the nearest place at all
            let free: Vec<usize> = (0..self.grid.len()).filter(|&k| self.free(k)).collect();
            let mut spots: Vec<(usize, f64)> = free
                .into_iter()
                .map(|k| (k, self.grid.centre(k).distance_squared(at)))
                .collect();
            spots.sort_by(|a, b| a.1.total_cmp(&b.1));
            let k = spots
                .into_iter()
                .map(|(k, _)| k)
                .find(|&k| place(self, k))?;
            let near = self.grid.centre(k);
            let to = self.back_along(near).last().copied().unwrap_or(near);
            (to, Piece::Jump(to))
        };
        let heading = self.heading_at(to).expect("material in reach");
        self.pieces.push(piece);
        Some((to, heading))
    }

    /// Which way a cut from `p` sets off: along the nearest material, with it on the side
    /// the cut direction wants (on the right going climb: a quarter turn left of it).
    fn heading_at(&mut self, p: Point) -> Option<Point> {
        let k = self.grid.index(self.grid.at(p))?;
        let (a, b) = self.nearest_material(k)?;
        let towards = Point::new(f64::from(a), f64::from(b)).normalize_or(Point::X);
        Some(self.turned(towards, FRAC_PI_2))
    }

    /// The way back from `to`, through cleared space and the same distance from the
    /// material, against the way a cut from there would go, to where the material's edge
    /// begins (at a wall, say), or [`BACK_ALONG`] bit radii back at most. A cut from
    /// there takes the whole edge in one slice, wall to wall, instead of the part ahead
    /// of `to` and a link back for the rest: in a corner, one arc across it per bite
    /// instead of many short slices into it.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn back_along(&mut self, to: Point) -> Vec<Point> {
        let enough = self.enough();
        let mut way = vec![];
        let Some(k) = self.grid.index(self.grid.at(to)) else {
            return way;
        };
        let Some(gap) = self.gap(k) else {
            return way;
        };
        let most = (BACK_ALONG * self.radius / self.step).ceil() as usize;
        let mut at = to;
        let mut was: Option<Point> = None;
        for _ in 0..most {
            let Some(heading) = self.heading_at(at) else {
                break;
            };
            // never doubling back round the end of the material
            if was.is_some_and(|w| w.dot(heading) < 0.5) {
                break;
            }
            let mut next = at - self.step * heading;
            // held the same distance from the material as the edge curves
            if let Some(k) = self.grid.index(self.grid.at(next))
                && let (Some(g), Some((a, b))) = (self.gap(k), self.nearest_material(k))
            {
                let towards = Point::new(f64::from(a), f64::from(b)).normalize_or_zero();
                next += (g - gap).clamp(-self.step, self.step) * towards;
            }
            let Some(k) = self.grid.index(self.grid.at(next)) else {
                break;
            };
            let room = self.gap(k).is_some_and(|g| g <= self.radius + self.bite);
            if self.tried[k]
                || !room
                || !self.free(k)
                || self.in_reach(next) < enough
                || !self.clear_between(at, next)
            {
                break;
            }
            way.push(next);
            at = next;
            was = Some(heading);
        }
        // ending in the middle of a cell, where the bit is known to be clear of the material
        if let Some(last) = way.last_mut()
            && let Some(k) = self.grid.index(self.grid.at(*last))
        {
            *last = self.grid.centre(k);
        }
        way
    }

    /// Whether the bit goes straight from `a` to `b` clear of the material.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn clear_between(&mut self, a: Point, b: Point) -> bool {
        let steps = (a.distance(b) / self.grid.cell).ceil().max(1.0);
        (1..=steps as usize).all(|n| {
            let p = a.lerp(b, n as f64 / steps);
            self.grid
                .index(self.grid.at(p))
                .is_some_and(|k| self.free(k))
        })
    }
}

#[cfg(test)]
mod tests;
