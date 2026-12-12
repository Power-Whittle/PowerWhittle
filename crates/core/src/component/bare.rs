//! The bare board: the cells of the model's shape that no component covers, and how deep a
//! 3D toolpath clears them.

use super::MachiningBoundary;
use crate::simulation::Material;

/// Fills the cells of the model's unseated `shape` that no component covers (NaN) as a 3D
/// toolpath working within `limit` clears them. With Material Boundary the whole block is
/// machined, so the bare board goes down to the model's edge: each cell takes the height of
/// the nearest covered cell, or the zero plane where that is lower (a raised shape still
/// stands out of the board). Every other boundary leaves it at the zero plane, 0. With
/// nothing covered at all it is all the zero plane.
pub fn fill_bare_board(shape: &mut Material, limit: MachiningBoundary) {
    if limit == MachiningBoundary::Material
        && let Some(edge) = nearest_covered(shape)
    {
        for (h, e) in shape.heights.iter_mut().zip(edge) {
            if h.is_nan() {
                *h = e.min(0.0);
            }
        }
    }
    for h in shape.heights.iter_mut().filter(|h| h.is_nan()) {
        *h = 0.0;
    }
}

/// Each cell's nearest covered (not NaN) cell's height, by a two-pass chamfer sweep (steps
/// of 1 along a row or column and √2 across a corner, ties to the one met first); `None`
/// when no cell is covered.
fn nearest_covered(shape: &Material) -> Option<Vec<f64>> {
    let (columns, rows) = (shape.columns, shape.rows);
    let mut far: Vec<f64> = (shape.heights.iter())
        .map(|h| if h.is_nan() { f64::INFINITY } else { 0.0 })
        .collect();
    if far.iter().all(|d| d.is_infinite()) {
        return None;
    }
    let mut height = shape.heights.clone();
    let diagonal = std::f64::consts::SQRT_2;
    let mut look = |at: usize, from: usize, step: f64| {
        if far[from] + step < far[at] {
            far[at] = far[from] + step;
            height[at] = height[from];
        }
    };
    // down the grid from the first cell: the neighbours already passed
    for row in 0..rows {
        for column in 0..columns {
            let at = row * columns + column;
            if column > 0 {
                look(at, at - 1, 1.0);
            }
            if row > 0 {
                look(at, at - columns, 1.0);
                if column > 0 {
                    look(at, at - columns - 1, diagonal);
                }
                if column + 1 < columns {
                    look(at, at - columns + 1, diagonal);
                }
            }
        }
    }
    // and back up from the last
    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            let at = row * columns + column;
            if column + 1 < columns {
                look(at, at + 1, 1.0);
            }
            if row + 1 < rows {
                look(at, at + columns, 1.0);
                if column + 1 < columns {
                    look(at, at + columns + 1, diagonal);
                }
                if column > 0 {
                    look(at, at + columns - 1, diagonal);
                }
            }
        }
    }
    Some(height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Job;

    /// 10 x 10 cells of 1 mm, all bare but the four in the middle.
    fn shape(middle: f64) -> Material {
        let job = Job {
            width: 10.0,
            height: 10.0,
            ..Job::default()
        };
        let mut m = Material::new(&job, 10);
        m.heights.fill(f64::NAN);
        for row in 4..6 {
            for column in 4..6 {
                m.heights[row * 10 + column] = middle;
            }
        }
        m
    }

    #[test]
    fn material_boundary_clears_the_bare_board_down_to_a_sunken_edge() {
        let mut m = shape(-3.0);
        fill_bare_board(&mut m, MachiningBoundary::Material);
        assert!(m.heights.iter().all(|&h| h == -3.0), "{:?}", m.heights);
    }

    #[test]
    fn a_raised_edge_leaves_the_bare_board_at_the_zero_plane() {
        let mut m = shape(6.0);
        fill_bare_board(&mut m, MachiningBoundary::Material);
        assert_eq!(m.heights[0], 0.0);
        assert_eq!(m.heights[45], 6.0, "the model itself is kept");
    }

    #[test]
    fn each_bare_cell_takes_its_nearest_edge() {
        // the left half's edge is 2 mm down, the right half's 5 mm
        let mut m = shape(-2.0);
        for row in 0..10 {
            m.heights[row * 10 + 9] = -5.0;
        }
        fill_bare_board(&mut m, MachiningBoundary::Material);
        assert_eq!(m.heights[0], -2.0, "far corner, nearer the middle");
        assert_eq!(m.heights[8], -5.0, "next to the right edge's column");
        assert_eq!(
            m.heights[5 * 10 + 3],
            -2.0,
            "beside the middle, six from the right"
        );
    }

    #[test]
    fn other_boundaries_keep_the_zero_plane() {
        for limit in [
            MachiningBoundary::Model,
            MachiningBoundary::SelectedVectors,
            MachiningBoundary::SelectedLevel,
        ] {
            let mut m = shape(-3.0);
            fill_bare_board(&mut m, limit);
            assert_eq!(m.heights[0], 0.0, "{limit:?}");
            assert_eq!(m.heights[45], -3.0, "{limit:?}");
        }
    }

    #[test]
    fn nothing_covered_is_all_the_zero_plane() {
        let mut m = shape(1.0);
        m.heights.fill(f64::NAN);
        fill_bare_board(&mut m, MachiningBoundary::Material);
        assert!(m.heights.iter().all(|&h| h == 0.0));
    }
}
