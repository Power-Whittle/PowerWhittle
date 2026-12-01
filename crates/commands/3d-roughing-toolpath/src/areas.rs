//! Z Level roughing an area at a time: the separate areas each level cuts, the order they
//! are cut in, and the bit staying down inside each one. The runs of an area are cut
//! nearest first; when the next one is not just beside the last, the bit travels to it at
//! depth inside the area, through floor it has already cleared where it can, and lifts only
//! when the area is done.

use crate::Order;
use glam::DVec3;
use powerwhittle_core::entry::{Entry, path_moves};
use powerwhittle_core::geometry::Point;
use powerwhittle_core::simulation::Material;
use powerwhittle_core::toolpath::{Move, MoveKind, follow};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// A cell in no area.
const NONE: u32 = u32::MAX;

/// What one level cuts: the raster lines, and the profile passes round its edges.
#[derive(Default)]
pub(crate) struct LevelRuns {
    pub rasters: Vec<Vec<DVec3>>,
    pub rings: Vec<Vec<DVec3>>,
}

/// How the bit moves through the areas: what it may touch, and how it enters and leaves.
pub(crate) struct Cutting<'a> {
    pub grid: &'a Material,
    /// Where the bit's tip rests at each cell; infinite outside the boundary.
    pub tips: &'a [f64],
    pub levels: &'a [f64],
    pub order: Order,
    /// The profile passes go before the raster lines of their area (or after).
    pub rings_first: bool,
    pub radius: f64,
    /// Furthest the bit steps straight across to the next run.
    pub reach: f64,
    pub safe: f64,
    /// Ramp in when entering an area: the entry, or a plunge without it.
    pub ramp: Option<&'a Entry>,
    /// Whether a straight move keeps out of the model.
    pub clear: &'a dyn Fn(DVec3, DVec3) -> bool,
}

impl Cutting<'_> {
    /// The moves cutting every level's runs, an area at a time, lifting once per area.
    pub(crate) fn moves(&self, per_level: Vec<LevelRuns>) -> Vec<Move> {
        let labels: Vec<Vec<u32>> = self
            .levels
            .iter()
            .map(|&level| label_areas(self.grid, self.tips, level))
            .collect();
        // each level's runs, sorted into its areas
        let mut sorted: Vec<HashMap<u32, LevelRuns>> = vec![];
        let mut seen: Vec<Vec<u32>> = vec![];
        for (i, runs) in per_level.into_iter().enumerate() {
            let mut areas: HashMap<u32, LevelRuns> = HashMap::new();
            let mut order = vec![];
            let mut put = |run: Vec<DVec3>, ring: bool| {
                let a = run
                    .iter()
                    .find_map(|&q| self.cell(&labels[i], q))
                    .map_or(0, |c| labels[i][c]);
                if !order.contains(&a) {
                    order.push(a);
                }
                let to = areas.entry(a).or_default();
                if ring {
                    to.rings.push(run);
                } else {
                    to.rasters.push(run);
                }
            };
            for run in runs.rasters {
                put(run, false);
            }
            for run in runs.rings {
                put(run, true);
            }
            sorted.push(areas);
            seen.push(order);
        }
        let mut buffers = Buffers::new(self.grid.rows * self.grid.columns);
        let mut moves = vec![];
        for (i, a) in self.area_order(&labels, &seen) {
            if let Some(runs) = sorted[i].remove(&a) {
                self.cut_area(i, a, &labels[i], runs, &mut buffers, &mut moves);
            }
        }
        moves
    }

    /// The (level, area) pairs in the order they are cut.
    fn area_order(&self, labels: &[Vec<u32>], seen: &[Vec<u32>]) -> Vec<(usize, u32)> {
        match self.order {
            Order::LevelByLevel => seen
                .iter()
                .enumerate()
                .flat_map(|(i, areas)| areas.iter().map(move |&a| (i, a)))
                .collect(),
            Order::DepthFirst => {
                // the areas one level down that lie under each area, in the order their runs
                // came: a deeper area lies wholly inside one area of the level above
                let under: Vec<HashMap<u32, Vec<u32>>> = (1..labels.len())
                    .map(|i| {
                        let mut parent: HashMap<u32, u32> = HashMap::new();
                        for (c, &b) in labels[i].iter().enumerate() {
                            if b != NONE {
                                parent.entry(b).or_insert(labels[i - 1][c]);
                            }
                        }
                        let mut under: HashMap<u32, Vec<u32>> = HashMap::new();
                        for &b in &seen[i] {
                            let p = parent.get(&b).copied().unwrap_or(0);
                            under.entry(p).or_default().push(b);
                        }
                        under
                    })
                    .collect();
                let mut order = vec![];
                let mut stack: Vec<(usize, u32)> = seen
                    .first()
                    .map_or(vec![], |top| top.iter().rev().map(|&a| (0, a)).collect());
                while let Some((i, a)) = stack.pop() {
                    order.push((i, a));
                    if let Some(below) = under.get(i).and_then(|u| u.get(&a)) {
                        stack.extend(below.iter().rev().map(|&b| (i + 1, b)));
                    }
                }
                // anything not under an area cut above (its runs strayed off the labels)
                for (i, areas) in seen.iter().enumerate() {
                    for &a in areas {
                        if !order.contains(&(i, a)) {
                            order.push((i, a));
                        }
                    }
                }
                order
            }
        }
    }

    /// One area's runs at level `i`: enter, cut them all staying down, lift once.
    fn cut_area(
        &self,
        i: usize,
        area: u32,
        labels: &[u32],
        runs: LevelRuns,
        buffers: &mut Buffers,
        moves: &mut Vec<Move>,
    ) {
        let (first, then) = if self.rings_first {
            ((runs.rings, false), (runs.rasters, true))
        } else {
            ((runs.rasters, true), (runs.rings, false))
        };
        buffers.clear_cleared();
        let mut at: Option<DVec3> = None;
        for (mut pending, reversible) in [first, then] {
            pending.retain(|r| !r.is_empty());
            while !pending.is_empty() {
                let Some(end) = at else {
                    let run = pending.remove(0);
                    self.enter(i, &run, moves);
                    self.mark(labels, area, &run, buffers);
                    at = run.last().copied();
                    continue;
                };
                for run in &mut pending {
                    start_nearest(run, end);
                }
                let next = self
                    .beside(end, &pending, reversible)
                    .map(|(j, reverse)| (j, reverse, vec![]))
                    .or_else(|| self.route(i, end, labels, area, &pending, reversible, buffers));
                let Some((j, reverse, link)) = next else {
                    // no way there at depth: lift over to it
                    let run = pending.remove(0);
                    self.enter(i, &run, moves);
                    self.mark(labels, area, &run, buffers);
                    at = run.last().copied();
                    continue;
                };
                let mut run = pending.remove(j);
                if reverse {
                    run.reverse();
                }
                moves.pop(); // the rapid up at the end of the run before
                let mut path = vec![end];
                path.extend(link);
                path.push(run[0]);
                moves.extend(path[1..].iter().chain(&run[1..]).map(|&to| Move {
                    kind: MoveKind::Cut,
                    to,
                }));
                moves.push(Move {
                    kind: MoveKind::Rapid,
                    to: run[run.len() - 1].truncate().extend(self.safe),
                });
                self.mark(labels, area, &path, buffers);
                self.mark(labels, area, &run, buffers);
                at = run.last().copied();
            }
        }
    }

    /// Down to the start of `run` from the safe height, ramping when asked, then along it
    /// and back up.
    fn enter(&self, i: usize, run: &[DVec3], moves: &mut Vec<Move>) {
        let level = self.levels[i];
        let flat = run.iter().all(|q| (q.z - level).abs() < 1e-9);
        match self.ramp {
            Some(entry) if flat && run.len() > 1 => {
                let above = if i == 0 { 0.0 } else { self.levels[i - 1] };
                let points: Vec<Point> = run.iter().map(|q| q.truncate()).collect();
                moves.extend(path_moves(
                    &points,
                    false,
                    &[level],
                    above,
                    self.safe,
                    entry,
                ));
            }
            _ => moves.extend(follow(run, self.safe)),
        }
    }

    /// The nearest pending run starting (or, if it may be cut backwards, ending) within
    /// reach of `end`, with a straight move to it clear of the model.
    fn beside(
        &self,
        end: DVec3,
        pending: &[Vec<DVec3>],
        reversible: bool,
    ) -> Option<(usize, bool)> {
        let mut near: Vec<(f64, usize, bool)> = vec![];
        for (j, run) in pending.iter().enumerate() {
            let ends = [(run[0], false), (run[run.len() - 1], true)];
            for &(p, reverse) in &ends[..if reversible { 2 } else { 1 }] {
                let d = end.truncate().distance(p.truncate());
                if d <= self.reach {
                    near.push((d, j, reverse));
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter().find_map(|(_, j, reverse)| {
            let run = &pending[j];
            let to = if reverse { run[run.len() - 1] } else { run[0] };
            (self.clear)(end, to).then_some((j, reverse))
        })
    }

    /// The pending run cheapest to travel to at depth from `end`, inside the area, and the
    /// way there: the bit prefers floor it has cleared already to slotting through stock.
    #[expect(
        clippy::too_many_arguments,
        reason = "the search's inputs and its buffers"
    )]
    fn route(
        &self,
        level: usize,
        end: DVec3,
        labels: &[u32],
        area: u32,
        pending: &[Vec<DVec3>],
        reversible: bool,
        buffers: &mut Buffers,
    ) -> Option<(usize, bool, Vec<DVec3>)> {
        let from = self.cell(labels, end)?;
        let mut targets: HashMap<usize, (usize, bool)> = HashMap::new();
        for (j, run) in pending.iter().enumerate() {
            let ends = [(run[0], false), (run[run.len() - 1], true)];
            for &(p, reverse) in &ends[..if reversible { 2 } else { 1 }] {
                if let Some(c) = self.cell(labels, p) {
                    targets.entry(c).or_insert((j, reverse));
                }
            }
        }
        let to = buffers.nearest(self.grid.columns, labels, area, from, &targets)?;
        let (j, reverse) = targets[&to];
        let cells = buffers.path(from, to);
        let centres: Vec<Point> = cells
            .iter()
            .map(|&c| {
                self.grid
                    .centre(c % self.grid.columns, c / self.grid.columns)
            })
            .collect();
        let z = self.levels[level];
        let run = &pending[j];
        let start = if reverse { run[run.len() - 1] } else { run[0] };
        let middle = self.straighten(&centres, z, labels, area);
        // a profile pass can end riding up over a step: across at that height, then down
        let (first, last) = (middle[0], middle[middle.len() - 1]);
        let mut way = vec![end, first.extend(end.z)];
        way.extend(middle.iter().map(|p| p.extend(z)));
        way.extend([last.extend(start.z), start]);
        way.dedup_by(|a, b| a.distance(*b) < 1e-9);
        // the cell centres are clear of the model; between them is checked here
        way.windows(2)
            .all(|w| (self.clear)(w[0], w[1]))
            .then(|| (j, reverse, way[1..way.len() - 1].to_vec()))
    }

    /// The fewest of `points` that keep every straight move between them inside the area.
    fn straighten(&self, points: &[Point], z: f64, labels: &[u32], area: u32) -> Vec<Point> {
        let Some(&first) = points.first() else {
            return vec![];
        };
        let mut kept = vec![first];
        let mut from = 0;
        let mut j = 1;
        while j < points.len() {
            let (a, b) = (
                points[from],
                points.get(j + 1).copied().unwrap_or(points[j]),
            );
            if j + 1 < points.len()
                && self.inside(a, b, labels, area)
                && (self.clear)(a.extend(z), b.extend(z))
            {
                j += 1;
                continue;
            }
            kept.push(points[j]);
            from = j;
            j += 1;
        }
        kept
    }

    /// Whether the bit's centre stays on cells of `area` all the way from `a` to `b`.
    fn inside(&self, a: Point, b: Point, labels: &[u32], area: u32) -> bool {
        let steps = (a.distance(b) / (self.grid.cell / 2.0)).ceil().max(1.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count"
        )]
        let n = steps as usize;
        (0..=n).all(|k| {
            #[expect(clippy::cast_precision_loss, reason = "a small count")]
            let p = a.lerp(b, k as f64 / steps);
            self.index(p).is_some_and(|c| labels[c] == area)
        })
    }

    /// The cells the bit has swept along `path`, noted as cleared in `area`.
    fn mark(&self, labels: &[u32], area: u32, path: &[DVec3], buffers: &mut Buffers) {
        let (columns, cell) = (self.grid.columns, self.grid.cell);
        let reach = (self.radius / cell).ceil();
        let segments: Vec<(Point, Point)> = match path {
            [] => vec![],
            [only] => vec![(only.truncate(), only.truncate())],
            _ => path
                .windows(2)
                .map(|w| (w[0].truncate(), w[1].truncate()))
                .collect(),
        };
        for (a, b) in segments {
            let (lo, hi) = (a.min(b), a.max(b));
            let span = |v: f64, o: f64, most: usize| clamped_cell((v - o) / cell, most);
            let o = self.grid.origin;
            let (c0, c1) = (
                span(lo.x - reach * cell, o.x, columns - 1),
                span(hi.x + reach * cell, o.x, columns - 1),
            );
            let (r0, r1) = (
                span(lo.y - reach * cell, o.y, self.grid.rows - 1),
                span(hi.y + reach * cell, o.y, self.grid.rows - 1),
            );
            for r in r0..=r1 {
                for c in c0..=c1 {
                    let i = r * columns + c;
                    if labels[i] == area
                        && !buffers.cleared[i]
                        && distance_to_segment(self.grid.centre(c, r), a, b) <= self.radius
                    {
                        buffers.cleared[i] = true;
                        buffers.cleared_cells.push(i);
                    }
                }
            }
        }
    }

    /// The grid cell under `p`, if on the grid.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked cell index"
    )]
    fn index(&self, p: Point) -> Option<usize> {
        let g = self.grid;
        let c = ((p.x - g.origin.x) / g.cell).floor();
        let r = ((p.y - g.origin.y) / g.cell).floor();
        let on = c >= 0.0 && r >= 0.0 && (c as usize) < g.columns && (r as usize) < g.rows;
        on.then(|| r as usize * g.columns + c as usize)
    }

    /// The cell of an area under `p`, or beside it: a run can start on the boundary, just
    /// off the cells inside it.
    fn cell(&self, labels: &[u32], p: DVec3) -> Option<usize> {
        let cell = self.grid.cell;
        [
            (0.0, 0.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, -1.0),
            (0.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (1.0, 1.0),
        ]
        .iter()
        .find_map(|&(dx, dy)| {
            self.index(p.truncate() + Point::new(dx, dy) * cell)
                .filter(|&c| labels[c] != NONE)
        })
    }
}

/// The cell index at `at` cells along, kept on the grid's `0..=most`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "clamped to a grid's size"
)]
fn clamped_cell(at: f64, most: usize) -> usize {
    at.floor().clamp(0.0, most as f64) as usize
}

/// A closed loop started again at its point nearest `to` (an open run is left as it is).
fn start_nearest(run: &mut Vec<DVec3>, to: DVec3) {
    let n = run.len();
    if n < 3 || run[0].distance(run[n - 1]) > 1e-6 {
        return;
    }
    let flat = to.truncate();
    let nearest = (0..n - 1)
        .min_by(|&a, &b| {
            let d = |k: usize| run[k].truncate().distance(flat);
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(0);
    if nearest > 0 {
        run.pop();
        run.rotate_left(nearest);
        run.push(run[0]);
    }
}

/// Rings `spacing` apart round the edges of what a level cuts, from the edge (or one
/// ring in, `past_edge`) to the middle of each area: where the bit's centre goes to clear
/// it from the outside in. Each is a closed line (its first point again at the end).
pub(crate) fn offset_rings(
    grid: &Material,
    tips: &[f64],
    level: f64,
    spacing: f64,
    past_edge: bool,
) -> Vec<Vec<Point>> {
    use powerwhittle_core::trace::{self, Grid};
    let at = Grid {
        columns: grid.columns,
        rows: grid.rows,
        origin: grid.origin,
        cell: grid.cell,
    };
    let cuts = |i: usize| tips[i] <= level + 1e-9;
    // how far in from the area's edge each cell's centre is, mm
    let inset: Vec<f64> = distances(grid.columns, grid.rows, cuts)
        .into_iter()
        .map(|d| d.sqrt() * grid.cell - grid.cell)
        .collect();
    let mut rings = vec![];
    for k in usize::from(past_edge).. {
        #[expect(clippy::cast_precision_loss, reason = "a ring count")]
        let from = k as f64 * spacing - 1e-9;
        if !inset.iter().any(|&d| d >= from) {
            break;
        }
        for ring in trace::outlines(at, |c, r| inset[r * grid.columns + c] >= from) {
            let mut points = trace::simplify(&ring, grid.cell / 2.0);
            if let Some(&first) = points.first() {
                points.push(first);
                rings.push(points);
            }
        }
    }
    rings
}

/// The squared distance, in cells, from each cell where `inside` holds to the nearest cell
/// where it does not (or off the grid); 0 for those. Exact, by lower envelopes of parabolas
/// a column and then a row at a time.
fn distances(columns: usize, rows: usize, inside: impl Fn(usize) -> bool) -> Vec<f64> {
    // a border of outside cells round the grid
    let (w, h) = (columns + 2, rows + 2);
    let mut d: Vec<f64> = (0..w * h)
        .map(|i| {
            let (c, r) = (i % w, i / w);
            let on = c > 0 && r > 0 && c <= columns && r <= rows;
            if on && inside((r - 1) * columns + c - 1) {
                f64::INFINITY
            } else {
                0.0
            }
        })
        .collect();
    let mut line = vec![];
    for c in 0..w {
        line.clear();
        line.extend((0..h).map(|r| d[r * w + c]));
        for (r, v) in envelope(&line).into_iter().enumerate() {
            d[r * w + c] = v;
        }
    }
    for r in 0..h {
        let row = envelope(&d[r * w..(r + 1) * w]);
        d[r * w..(r + 1) * w].copy_from_slice(&row);
    }
    (0..columns * rows)
        .map(|i| d[(i / columns + 1) * w + i % columns + 1])
        .collect()
}

/// One line of the distance transform: for each place, the least of `f[q] + (place - q)²`.
#[expect(clippy::cast_precision_loss, reason = "grid indices")]
fn envelope(f: &[f64]) -> Vec<f64> {
    let len = f.len();
    // the parabolas on the lower envelope, and where each takes over
    let mut hull: Vec<usize> = vec![];
    let mut starts: Vec<f64> = vec![];
    for q in 0..len {
        if f[q].is_infinite() {
            continue;
        }
        loop {
            let Some(&top) = hull.last() else {
                hull.push(q);
                starts.push(f64::NEG_INFINITY);
                break;
            };
            let (qf, pf) = (q as f64, top as f64);
            let meets = ((f[q] + qf * qf) - (f[top] + pf * pf)) / (2.0 * (qf - pf));
            if meets <= starts[starts.len() - 1] {
                hull.pop();
                starts.pop();
            } else {
                hull.push(q);
                starts.push(meets);
                break;
            }
        }
    }
    let mut out = vec![f64::INFINITY; len];
    if hull.is_empty() {
        return out;
    }
    let mut at = 0;
    for (x, value) in out.iter_mut().enumerate() {
        let xf = x as f64;
        while at + 1 < hull.len() && starts[at + 1] < xf {
            at += 1;
        }
        let nearest = hull[at] as f64;
        *value = (xf - nearest) * (xf - nearest) + f[hull[at]];
    }
    out
}

/// How far `p` is from the segment `a`-`b`.
fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 {
        ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    p.distance(a + ab * t)
}

/// The separate areas a level cuts, as a label per cell of the grid: where the bit's tip
/// rests no higher than the level ([`NONE`] elsewhere).
pub(crate) fn label_areas(grid: &Material, tips: &[f64], level: f64) -> Vec<u32> {
    let (columns, rows) = (grid.columns, grid.rows);
    let mut label = vec![NONE; rows * columns];
    let mut next = 0;
    for start in 0..rows * columns {
        if label[start] != NONE || tips[start] > level + 1e-9 {
            continue;
        }
        let mut stack = vec![start];
        label[start] = next;
        while let Some(i) = stack.pop() {
            let (c, r) = (i % columns, i / columns);
            let around = [
                (c > 0).then(|| i - 1),
                (c + 1 < columns).then(|| i + 1),
                (r > 0).then(|| i - columns),
                (r + 1 < rows).then(|| i + columns),
            ];
            for j in around.into_iter().flatten() {
                if label[j] == NONE && tips[j] <= level + 1e-9 {
                    label[j] = next;
                    stack.push(j);
                }
            }
        }
        next += 1;
    }
    label
}

/// Travelling through cleared floor costs this much less than slotting through stock.
const STOCK_COST: f64 = 4.0;

/// And travelling along the very edge of the area this much more again.
const EDGE_COST: f64 = 10.0;

/// Working space kept between areas, so a big grid is not allocated again for each.
struct Buffers {
    cleared: Vec<bool>,
    cleared_cells: Vec<usize>,
    cost: Vec<f64>,
    came_from: Vec<usize>,
    touched: Vec<usize>,
}

/// A cell waiting in the search, cheapest first.
#[derive(PartialEq)]
struct Waiting(f64, usize);

impl Eq for Waiting {}

impl PartialOrd for Waiting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Waiting {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

impl Buffers {
    fn new(cells: usize) -> Self {
        Self {
            cleared: vec![false; cells],
            cleared_cells: vec![],
            cost: vec![f64::INFINITY; cells],
            came_from: vec![usize::MAX; cells],
            touched: vec![],
        }
    }

    fn clear_cleared(&mut self) {
        for i in self.cleared_cells.drain(..) {
            self.cleared[i] = false;
        }
    }

    /// The target cell cheapest to reach from `from` through cells of `area`, searched
    /// outwards cheapest first, with the way back kept for [`Self::path`].
    fn nearest<T>(
        &mut self,
        columns: usize,
        labels: &[u32],
        area: u32,
        from: usize,
        targets: &HashMap<usize, T>,
    ) -> Option<usize> {
        for i in self.touched.drain(..) {
            self.cost[i] = f64::INFINITY;
            self.came_from[i] = usize::MAX;
        }
        let rows = labels.len() / columns;
        let mut heap = BinaryHeap::new();
        self.cost[from] = 0.0;
        self.touched.push(from);
        heap.push(Waiting(0.0, from));
        while let Some(Waiting(cost, i)) = heap.pop() {
            if cost > self.cost[i] {
                continue;
            }
            if targets.contains_key(&i) {
                return Some(i);
            }
            let (c, r) = (i % columns, i / columns);
            for (dc, dr, step) in [
                (-1, 0, 1.0),
                (1, 0, 1.0),
                (0, -1, 1.0),
                (0, 1, 1.0),
                (-1, -1, std::f64::consts::SQRT_2),
                (1, -1, std::f64::consts::SQRT_2),
                (-1, 1, std::f64::consts::SQRT_2),
                (1, 1, std::f64::consts::SQRT_2),
            ] {
                let (Some(c), Some(r)) = (c.checked_add_signed(dc), r.checked_add_signed(dr))
                else {
                    continue;
                };
                if c >= columns || r >= rows {
                    continue;
                }
                let j = r * columns + c;
                if labels[j] != area {
                    continue;
                }
                // a cell on the area's edge is clear of the model only at its centre: keep
                // a cell in, where a move between centres is clear too
                let edge = [
                    (-1, 0),
                    (1, 0),
                    (0, -1),
                    (0, 1),
                    (-1, -1),
                    (1, -1),
                    (-1, 1),
                    (1, 1),
                ]
                .iter()
                .any(|&(dc, dr)| {
                    let (Some(c), Some(r)) = (c.checked_add_signed(dc), r.checked_add_signed(dr))
                    else {
                        return true;
                    };
                    c >= columns || r >= rows || labels[r * columns + c] != area
                });
                let per_cell = if self.cleared[j] { 1.0 } else { STOCK_COST };
                let through = cost + step * per_cell * if edge { EDGE_COST } else { 1.0 };
                if through < self.cost[j] {
                    if self.cost[j].is_infinite() {
                        self.touched.push(j);
                    }
                    self.cost[j] = through;
                    self.came_from[j] = i;
                    heap.push(Waiting(through, j));
                }
            }
        }
        None
    }

    /// The cells from `from` to `to` found by the last [`Self::nearest`].
    fn path(&self, from: usize, to: usize) -> Vec<usize> {
        let mut cells = vec![to];
        let mut at = to;
        while at != from {
            at = self.came_from[at];
            cells.push(at);
        }
        cells.reverse();
        cells
    }
}
