//! The carved height grid as Final Rendering reads it, and its max-height pyramid.
//!
//! The grid is the same one the 3D view draws: square cells, row by row from the material's
//! lower left corner, each holding the material between its underside (the block's bottom,
//! or a double-sided job's cut underside) and its top. The pyramid halves the grid level by
//! level, each cell keeping the highest top and the lowest underside of the four under it, so
//! a ray crossing empty air steps over a whole level's cell at a time.
//!
//! Heights in the pyramid are in cells, not millimetres, so the march works in one unit.

/// A top meaning no material in the cell (the grid's NaN, which shaders cannot be trusted
/// with): lower than anything a ray reaches.
pub const EMPTY: f32 = -1.0e30;
/// An underside meaning no material in the cell: higher than anything a ray reaches.
pub const NO_UNDER: f32 = 1.0e30;
/// The most levels the pyramid has: the shader's table has room for this many, enough for a
/// grid 32,768 cells across.
pub const MOST_LEVELS: usize = 16;

/// The material to draw: its grid, in millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub columns: u32,
    pub rows: u32,
    /// A cell's edge, mm.
    pub cell: f64,
    /// The block's bottom, mm (under its top at 0).
    pub bottom: f64,
    /// Each cell's top, row by row; NaN where nothing is (no model there, cut away).
    pub top: Vec<f64>,
    /// Each cell's underside, row by row, for a double-sided job cut from below (NaN where
    /// nothing is left); empty for a flat underside at `bottom`.
    pub under: Vec<f64>,
    /// Each cell's painted colour, `0x01RRGGBB` in sRGB (0: the material's own); empty when
    /// nothing is painted.
    pub paint: Vec<u32>,
}

/// One level of the pyramid: its size in cells and where it starts in the pyramid's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub columns: u32,
    pub rows: u32,
    pub offset: u32,
}

/// The grid's max-height pyramid, heights in cells: level 0 is the grid itself, each level
/// after it half as many cells each way (rounded up), down to a single cell.
#[derive(Clone, Debug, PartialEq)]
pub struct Pyramid {
    pub levels: Vec<Level>,
    /// The highest top under each cell, level after level; [`EMPTY`] where nothing is.
    pub top: Vec<f32>,
    /// The lowest underside under each cell, level after level; [`NO_UNDER`] where nothing is.
    pub under: Vec<f32>,
    /// The lowest underside and highest top anywhere, cells: the box a ray is clipped to.
    pub lowest: f32,
    pub highest: f32,
}

impl Grid {
    /// The pyramid of this grid.
    #[expect(clippy::cast_possible_truncation, reason = "the card reads f32")]
    pub fn pyramid(&self) -> Pyramid {
        let cells = self.columns as usize * self.rows as usize;
        let mut top = Vec::with_capacity(cells * 4 / 3 + MOST_LEVELS);
        let mut under = Vec::with_capacity(top.capacity());
        for i in 0..cells {
            let t = self.top.get(i).copied().unwrap_or(f64::NAN);
            let u = if self.under.is_empty() {
                self.bottom
            } else {
                self.under.get(i).copied().unwrap_or(f64::NAN)
            };
            if t.is_nan() || u.is_nan() || t < u {
                top.push(EMPTY);
                under.push(NO_UNDER);
            } else {
                top.push((t / self.cell) as f32);
                under.push((u / self.cell) as f32);
            }
        }
        let mut levels = vec![Level {
            columns: self.columns,
            rows: self.rows,
            offset: 0,
        }];
        while levels.len() < MOST_LEVELS {
            let last = *levels.last().expect("level 0 is there");
            if last.columns <= 1 && last.rows <= 1 {
                break;
            }
            let next = Level {
                columns: last.columns.div_ceil(2),
                rows: last.rows.div_ceil(2),
                offset: u32::try_from(top.len()).expect("a grid the card can hold"),
            };
            for row in 0..next.rows {
                for column in 0..next.columns {
                    let (mut high, mut low) = (EMPTY, NO_UNDER);
                    for (c, r) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let (c, r) = (column * 2 + c, row * 2 + r);
                        if c < last.columns && r < last.rows {
                            let i = (last.offset + r * last.columns + c) as usize;
                            high = high.max(top[i]);
                            low = low.min(under[i]);
                        }
                    }
                    top.push(high);
                    under.push(low);
                }
            }
            levels.push(next);
        }
        let root = levels.last().expect("level 0 is there").offset as usize;
        let (highest, lowest) = (top[root..].iter().copied().fold(EMPTY, f32::max), {
            under[root..].iter().copied().fold(NO_UNDER, f32::min)
        });
        Pyramid {
            levels,
            top,
            under,
            lowest,
            highest,
        }
    }
}

impl Pyramid {
    /// Whether any cell holds material.
    pub fn any(&self) -> bool {
        self.highest > EMPTY && self.lowest < NO_UNDER
    }

    /// The highest top and lowest underside of cell (`column`, `row`) of `level`.
    pub fn at(&self, level: usize, column: u32, row: u32) -> (f32, f32) {
        let l = self.levels[level];
        let i = (l.offset + row * l.columns + column) as usize;
        (self.top[i], self.under[i])
    }

    /// The tops as the card's bytes.
    pub fn top_bytes(&self) -> Vec<u8> {
        self.top.iter().flat_map(|v| v.to_ne_bytes()).collect()
    }

    /// The undersides as the card's bytes.
    pub fn under_bytes(&self) -> Vec<u8> {
        self.under.iter().flat_map(|v| v.to_ne_bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn grid(columns: u32, rows: u32, heights: &[f64]) -> Grid {
        Grid {
            columns,
            rows,
            cell: 1.0,
            bottom: -10.0,
            top: heights.to_vec(),
            under: vec![],
            paint: vec![],
        }
    }

    #[test]
    fn each_level_keeps_the_highest_top_and_lowest_underside_under_it() {
        // 3 x 2: an odd count rounds up, the spare half cell keeping its one child
        let g = grid(3, 2, &[0.0, -1.0, -5.0, -2.0, 4.0, f64::NAN]);
        let p = g.pyramid();
        assert_eq!(
            p.levels,
            vec![
                Level {
                    columns: 3,
                    rows: 2,
                    offset: 0
                },
                Level {
                    columns: 2,
                    rows: 1,
                    offset: 6
                },
                Level {
                    columns: 1,
                    rows: 1,
                    offset: 8
                },
            ]
        );
        assert_eq!(p.at(0, 2, 1), (EMPTY, NO_UNDER));
        assert_eq!(p.at(1, 0, 0), (4.0, -10.0));
        assert_eq!(p.at(1, 1, 0), (-5.0, -10.0));
        assert_eq!(p.at(2, 0, 0), (4.0, -10.0));
        assert_eq!((p.lowest, p.highest), (-10.0, 4.0));
    }

    #[test]
    fn heights_are_counted_in_cells_and_a_cut_underside_is_kept() {
        let mut g = grid(2, 1, &[-1.0, -2.0]);
        g.cell = 0.5;
        g.under = vec![-3.0, f64::NAN];
        let p = g.pyramid();
        assert_eq!(p.at(0, 0, 0), (-2.0, -6.0));
        // nothing left under it: the cell is empty
        assert_eq!(p.at(0, 1, 0), (EMPTY, NO_UNDER));
    }

    #[test]
    fn a_grid_of_nothing_has_no_material() {
        let p = grid(2, 2, &[f64::NAN; 4]).pyramid();
        assert!(!p.any());
        assert!(grid(1, 1, &[0.0]).pyramid().any());
    }
}
