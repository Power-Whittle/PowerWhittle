//! The pieces a preview's cuts leave, for the preview's double-click that takes one away:
//! each piece of material the cuts right through have cut free, the tabs holding a part to
//! the waste counted as snapped.

use super::Material;
use crate::geometry::Point;
use std::collections::BTreeSet;

/// A cell of no piece: taken away, or cut right through.
const NONE: u32 = u32::MAX;
/// Marks a cell's label as a tab's (its index in [`Pieces::tabs`]) rather than a piece's.
const TAB: u32 = 1 << 31;

/// The material split into pieces: what is joined side to side, without a cut right
/// through or a tab between.
struct Pieces {
    /// Each cell's piece (an index into `all`), its tab (`TAB |` an index into `tabs`),
    /// or [`NONE`].
    label: Vec<u32>,
    all: Vec<Piece>,
    tabs: Vec<Tab>,
}

/// One piece of material.
struct Piece {
    /// Whether it runs to the material's edge.
    at_edge: bool,
    /// Its bounding box in cells, (columns, rows).
    size: (usize, usize),
}

/// A tab: material a cut right through ran over without going down to the underside,
/// joining pieces it would otherwise have cut apart.
struct Tab {
    /// The pieces it joins, in order.
    joins: Vec<u32>,
    /// The piece its stub stays on once snapped: the part, not the waste round it.
    owner: u32,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "cell counts and indices are small and non-negative"
)]
impl Material {
    /// Takes away the piece of material at `p` (the preview's double-click on a part, or on
    /// the waste cut free of it): every cell joined to it, side to side, without a cut right
    /// through or a tab between. Taken cells hold NaN, which the views leave out. Returns
    /// how many cells went.
    ///
    /// A tab (a cut right through that ran over material it left standing: see
    /// [`Material::cut_free`]) counts as snapped. Its stub stays on the part, as it does on
    /// the real cut: taking the waste leaves it, taking the part takes it with the part. Of
    /// the pieces a tab joins, the part is the one that does not run to the material's edge,
    /// or, when each does or none does, the smallest. With `stubs` false the stub goes with
    /// whichever piece it joins is taken first, so the part is left as if sanded flush.
    /// Clicking a tab takes the part it is on.
    ///
    /// None goes when `p` is off the material, cut through or already gone, or when nothing
    /// is cut free there: the piece would be all the material left and runs to the
    /// material's edge (an uncut block, a pocket, a part still joined by uncut material),
    /// even after other pieces were taken. A part cut free of the waste can still be taken
    /// once the waste is gone.
    pub fn remove_piece(&mut self, p: Point, stubs: bool) -> usize {
        let Some(i) = self.cell_at(p) else {
            return 0;
        };
        if !self.solid(self.heights[i]) {
            return 0;
        }
        let pieces = Pieces::of(self);
        let clicked = match pieces.label[i] {
            l if l & TAB != 0 => pieces.tabs[(l & !TAB) as usize].owner,
            l => l,
        };
        let snapped: Vec<bool> = pieces
            .tabs
            .iter()
            .map(|t| t.joins.contains(&clicked) && (t.owner == clicked || !stubs))
            .collect();
        let taken: Vec<usize> = (0..self.heights.len())
            .filter(|&k| match pieces.label[k] {
                NONE => false,
                l if l & TAB != 0 => snapped[(l & !TAB) as usize],
                l => l == clicked,
            })
            .collect();
        // all that is left and running to the material's edge: the block, or the waste with
        // whatever is still joined to it, never cut free of it, whatever was taken before
        let left = self.heights.iter().filter(|&&h| self.solid(h)).count();
        if taken.len() == left && taken.iter().any(|&k| self.on_edge(k)) {
            return 0;
        }
        for &k in &taken {
            self.heights[k] = f64::NAN;
        }
        taken.len()
    }

    /// Whether a double-click can take a piece away ([`Material::remove_piece`]): some
    /// piece is cut free, the tabs counted as snapped. A tab is material a cut right through
    /// ran over without going down to the underside: the cells that toolpath left standing
    /// lower than the top, joining pieces it has otherwise cut apart. Another toolpath's
    /// cuts (a rebate round the part, a pocket or a carving) are never tabs.
    pub fn cut_free(&self) -> bool {
        let pieces = Pieces::of(self);
        match &pieces.all[..] {
            [] => false,
            [one] => !one.at_edge,
            _ => true,
        }
    }

    /// The index of the cell under `p`, if it is on the material.
    fn cell_at(&self, p: Point) -> Option<usize> {
        let (column, row) = (
            ((p.x - self.origin.x) / self.cell).floor(),
            ((p.y - self.origin.y) / self.cell).floor(),
        );
        if column < 0.0 || row < 0.0 {
            return None;
        }
        let (column, row) = (column as usize, row as usize);
        (column < self.columns && row < self.rows).then_some(row * self.columns + column)
    }

    /// Whether a cell at height `h` is material: not taken away, nor cut right through.
    fn solid(&self, h: f64) -> bool {
        !h.is_nan() && !self.through(h)
    }

    /// Whether cell `i` is on the material's edge.
    fn on_edge(&self, i: usize) -> bool {
        let (c, r) = (i % self.columns, i / self.columns);
        c == 0 || r == 0 || c + 1 == self.columns || r + 1 == self.rows
    }

    /// The cells beside cell `i`, side to side.
    fn beside(&self, i: usize) -> impl Iterator<Item = usize> {
        let (c, r, columns) = (i % self.columns, i / self.columns, self.columns);
        [
            (c > 0).then(|| i - 1),
            (c + 1 < columns).then(|| i + 1),
            (r > 0).then(|| i - columns),
            (r + 1 < self.rows).then(|| i + columns),
        ]
        .into_iter()
        .flatten()
    }

    /// Labels each cell `member` keeps, still `NONE` in `label`, with its group of cells
    /// joined side to side, numbered from `first`; how many groups there were.
    fn group(&self, label: &mut [u32], first: u32, member: impl Fn(usize) -> bool) -> u32 {
        let mut next = first;
        let mut stack = vec![];
        for start in 0..label.len() {
            if label[start] != NONE || !member(start) {
                continue;
            }
            label[start] = next;
            stack.push(start);
            while let Some(i) = stack.pop() {
                for j in self.beside(i) {
                    if label[j] == NONE && member(j) {
                        label[j] = next;
                        stack.push(j);
                    }
                }
            }
            next += 1;
        }
        next - first
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a grid has far fewer than 2^31 pieces"
)]
impl Pieces {
    /// The pieces of `material`.
    fn of(material: &Material) -> Self {
        let cells = material.heights.len();
        // the toolpaths that cut right through somewhere: what else they left lower than
        // the top is a tab where it joins pieces, else just part of the piece it is on
        let through: BTreeSet<u32> = (0..cells)
            .filter(|&i| material.through(material.heights[i]))
            .map(|i| material.cut_by[i])
            .collect();
        let ran_over = |i: usize| {
            let h = material.heights[i];
            material.solid(h) && h < 0.0 && through.contains(&material.cut_by[i])
        };
        let mut label = vec![NONE; cells];
        let count = material.group(&mut label, 0, |i| {
            material.solid(material.heights[i]) && !ran_over(i)
        });
        // what each toolpath through ran over, in groups, each with the pieces beside it
        let mut over = vec![NONE; cells];
        let groups = material.group(&mut over, 0, ran_over) as usize;
        let mut beside: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); groups];
        for i in (0..cells).filter(|&i| over[i] != NONE) {
            for j in material.beside(i) {
                if label[j] != NONE {
                    beside[over[i] as usize].insert(label[j]);
                }
            }
        }
        // a group beside two pieces or more is a tab; any other is of the piece beside it,
        // or a piece of its own
        let mut pieces = count;
        let mut tab_of = vec![None; groups];
        let mut piece_of = vec![0; groups];
        let mut joins = vec![];
        for (group, near) in beside.into_iter().enumerate() {
            match near.len() {
                0 => {
                    piece_of[group] = pieces;
                    pieces += 1;
                }
                1 => piece_of[group] = *near.first().expect("one"),
                _ => {
                    tab_of[group] = Some(joins.len() as u32);
                    joins.push(near.into_iter().collect::<Vec<u32>>());
                }
            }
        }
        for i in (0..cells).filter(|&i| over[i] != NONE) {
            let group = over[i] as usize;
            label[i] = tab_of[group].map_or(piece_of[group], |tab| TAB | tab);
        }
        let mut found: Vec<Piece> = (0..pieces)
            .map(|_| Piece {
                at_edge: false,
                size: (0, 0),
            })
            .collect();
        let mut boxes = vec![(usize::MAX, usize::MAX, 0, 0); pieces as usize];
        for (i, &at) in label.iter().enumerate() {
            if at == NONE || at & TAB != 0 {
                continue;
            }
            let (c, r) = (i % material.columns, i / material.columns);
            let bounds = &mut boxes[at as usize];
            *bounds = (
                bounds.0.min(c),
                bounds.1.min(r),
                bounds.2.max(c),
                bounds.3.max(r),
            );
            found[at as usize].at_edge |= material.on_edge(i);
        }
        for (piece, bounds) in found.iter_mut().zip(boxes) {
            piece.size = (
                bounds.2.saturating_sub(bounds.0) + 1,
                bounds.3.saturating_sub(bounds.1) + 1,
            );
        }
        let tabs = joins
            .into_iter()
            .map(|joins| {
                // the part: not out to the edge, else the smallest
                let owner = *joins
                    .iter()
                    .min_by_key(|&&id| {
                        let piece = &found[id as usize];
                        (piece.at_edge, piece.size.0 * piece.size.1)
                    })
                    .expect("a tab joins pieces");
                Tab { joins, owner }
            })
            .collect();
        Self {
            label,
            all: found,
            tabs,
        }
    }
}
