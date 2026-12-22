//! The ray-march through the pyramid, on the processor: the twin of `march` in `trace.wgsl`,
//! line for line, so the tests can say where a ray must land and the card's answer can be
//! checked against it.
//!
//! A cell of the grid is a column of material between its underside and its top. The ray
//! starts at the pyramid's top level; where a cell's height range is clear of the ray's
//! height over that cell it steps over the whole cell and goes up a level, else it goes down
//! a level, until at level 0 it meets a column: through its top, its underside, or (crossing
//! into the cell lower than its top) its side.

use crate::grid::Pyramid;
use glam::Vec3;

/// The most steps a ray takes before it counts as missing: enough to cross a grid of many
/// thousand cells at a grazing angle. A fixed bound, as the shader's loop needs one.
pub const MOST_STEPS: u32 = 8192;

/// Where the ray meets a column: through its top, its underside, or a side, which faces
/// `-x` or `+x` (axis 0) or `-y` or `+y` (axis 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Side { axis: u8, outward: i8 },
}

/// The first column a ray meets: how far along it (in cells, the ray's direction being
/// unit length in cells), which cell, and through which face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub t: f32,
    pub column: u32,
    pub row: u32,
    pub face: Face,
}

/// A hair past a cell's edge: where the ray is taken to be in the next cell.
fn nudge(t: f32) -> f32 {
    t + 2.0e-3 + t.abs() * 1.0e-6
}

/// The span of the ray inside the box `lo..hi`: its start and end and the axis through whose
/// faces it came in (3: it starts inside).
fn clip(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> Option<(f32, f32, u8)> {
    let (mut near, mut far, mut axis) = (f32::NEG_INFINITY, f32::INFINITY, 3u8);
    for a in 0..3 {
        if d[a] == 0.0 {
            if o[a] < lo[a] || o[a] > hi[a] {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((lo[a] - o[a]) / d[a], (hi[a] - o[a]) / d[a]);
        let (t0, t1) = (t0.min(t1), t0.max(t1));
        if t0 > near {
            near = t0;
            axis = u8::try_from(a).expect("three axes");
        }
        far = far.min(t1);
    }
    if near < 0.0 {
        (near, axis) = (0.0, 3);
    }
    (near <= far).then_some((near, far, axis))
}

/// The first column the ray from `o` along `d` (cells, `d` of unit length) meets in `p`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    reason = "cell indices are small and clamped into the grid"
)]
pub fn march(p: &Pyramid, o: Vec3, d: Vec3) -> Option<Hit> {
    if !p.any() {
        return None;
    }
    let base = p.levels[0];
    let lo = Vec3::new(0.0, 0.0, p.lowest);
    let hi = Vec3::new(base.columns as f32, base.rows as f32, p.highest);
    let (mut t, end, mut axis) = clip(o, d, lo, hi)?;
    // where the ray last crossed into a cell, before the nudge past its edge
    let mut crossed = t;
    let top = p.levels.len() - 1;
    let mut level = top;
    for _ in 0..MOST_STEPS {
        if t > end {
            return None;
        }
        let at = o + d * t;
        let l = p.levels[level];
        let size = (1u32 << level) as f32;
        let column = ((at.x / size).floor() as i32).clamp(0, l.columns as i32 - 1) as u32;
        let row = ((at.y / size).floor() as i32).clamp(0, l.rows as i32 - 1) as u32;
        // where the ray leaves this cell across x, across y, or the box
        let exit = |at: f32, d: f32, cell: u32| {
            if d > 0.0 {
                ((cell + 1) as f32 * size - at) / d
            } else if d < 0.0 {
                (cell as f32 * size - at) / d
            } else {
                f32::INFINITY
            }
        };
        let (tx, ty) = (t + exit(at.x, d.x, column), t + exit(at.y, d.y, row));
        let (mut leave, mut across) = (end, 3u8);
        if tx < leave {
            (leave, across) = (tx, 0);
        }
        if ty < leave {
            (leave, across) = (ty, 1);
        }
        let (high, low) = p.at(level, column, row);
        let (za, zb) = (o.z + d.z * t, o.z + d.z * leave);
        if za.min(zb) > high || za.max(zb) < low {
            (crossed, t, axis) = (leave, nudge(leave), across);
            level = (level + 1).min(top);
            continue;
        }
        if level > 0 {
            level -= 1;
            continue;
        }
        // the column itself, between its underside and its top
        let (mut enter, mut out, mut through_z) = (t, leave, false);
        if d.z != 0.0 {
            let (a, b) = ((low - o.z) / d.z, (high - o.z) / d.z);
            if a.min(b) > enter {
                (enter, through_z) = (a.min(b), true);
            }
            out = out.min(a.max(b));
        }
        if enter > out {
            (crossed, t, axis) = (leave, nudge(leave), across);
            level = (level + 1).min(top);
            continue;
        }
        let face = if through_z || axis == 2 || axis == 3 {
            if d.z < 0.0 { Face::Top } else { Face::Bottom }
        } else {
            // met on its edge: where the ray crossed it, not the nudge past
            enter = crossed;
            Face::Side {
                axis,
                outward: if d[usize::from(axis)] > 0.0 { -1 } else { 1 },
            }
        };
        return Some(Hit {
            t: enter,
            column,
            row,
            face,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;

    /// 8 x 8 cells of 1 mm, the top at 0, with a pocket 3 deep over columns 2..=4 and rows
    /// 2..=5, a post standing 2 high at (6, 6), and a hole right through at (1, 6).
    fn small() -> Grid {
        let mut top = vec![0.0; 64];
        for r in 2..=5 {
            for c in 2..=4 {
                top[r * 8 + c] = -3.0;
            }
        }
        top[6 * 8 + 6] = 2.0;
        top[6 * 8 + 1] = f64::NAN;
        Grid {
            columns: 8,
            rows: 8,
            cell: 1.0,
            bottom: -10.0,
            top,
            under: vec![],
            paint: vec![],
        }
    }

    fn down(x: f32, y: f32) -> Option<Hit> {
        march(&small().pyramid(), Vec3::new(x, y, 50.0), -Vec3::Z)
    }

    #[test]
    fn straight_down_lands_on_the_top_of_the_cell_under_it() {
        let hit = down(0.5, 0.5).expect("the top");
        assert_eq!((hit.column, hit.row, hit.face), (0, 0, Face::Top));
        assert!((hit.t - 50.0).abs() < 1e-4, "{}", hit.t);
        // into the pocket, three deeper
        let hit = down(3.5, 3.5).expect("the pocket floor");
        assert_eq!((hit.column, hit.row, hit.face), (3, 3, Face::Top));
        assert!((hit.t - 53.0).abs() < 1e-4, "{}", hit.t);
        // on the post, two higher
        let hit = down(6.5, 6.5).expect("the post");
        assert!((hit.t - 48.0).abs() < 1e-4, "{}", hit.t);
    }

    #[test]
    fn through_a_hole_cut_right_through_nothing_is_met() {
        assert_eq!(down(1.5, 6.5), None);
        // and off the material
        assert_eq!(down(9.0, 1.0), None);
    }

    #[test]
    fn a_ray_across_the_pocket_meets_its_far_wall_side_on() {
        // 1 under the top, heading +x from over the pocket's near side
        let p = small().pyramid();
        let hit = march(&p, Vec3::new(2.2, 3.5, -1.0), Vec3::X).expect("the wall");
        assert_eq!(
            (hit.column, hit.row, hit.face),
            (
                5,
                3,
                Face::Side {
                    axis: 0,
                    outward: -1
                }
            )
        );
        assert!((hit.t - 2.8).abs() < 1e-3, "{}", hit.t);
    }

    #[test]
    fn from_the_side_the_block_s_edge_is_met_and_from_below_its_underside() {
        let p = small().pyramid();
        let hit = march(&p, Vec3::new(-5.0, 0.5, -5.0), Vec3::X).expect("the block's side");
        assert_eq!(
            (hit.column, hit.face),
            (
                0,
                Face::Side {
                    axis: 0,
                    outward: -1
                }
            )
        );
        assert!((hit.t - 5.0).abs() < 1e-4);
        let hit = march(&p, Vec3::new(0.5, 0.5, -40.0), Vec3::Z).expect("the bottom");
        assert_eq!(hit.face, Face::Bottom);
        assert!((hit.t - 30.0).abs() < 1e-4);
    }

    #[test]
    fn a_slanting_ray_over_the_top_passes_the_post_s_shadow_line_exactly() {
        // from the post's foot at 45 degrees up and away: clear of everything
        let p = small().pyramid();
        let d = Vec3::new(-1.0, 0.0, 1.0).normalize();
        assert_eq!(march(&p, Vec3::new(5.9, 6.5, 0.05), d), None);
        // towards the post, low: it is in the way
        let d = Vec3::new(1.0, 0.0, 0.2).normalize();
        let hit = march(&p, Vec3::new(4.5, 6.5, 0.05), d).expect("the post");
        assert_eq!((hit.column, hit.row), (6, 6));
    }

    #[test]
    fn a_double_sided_underside_is_met_where_it_is_cut_up() {
        let mut g = small();
        g.under = vec![-10.0; 64];
        g.under[0] = -4.0;
        let p = g.pyramid();
        let hit = march(&p, Vec3::new(0.5, 0.5, -40.0), Vec3::Z).expect("the cut underside");
        assert_eq!((hit.face, hit.column, hit.row), (Face::Bottom, 0, 0));
        assert!((hit.t - 36.0).abs() < 1e-4);
    }

    #[test]
    fn a_big_grid_is_crossed_without_running_out_of_steps() {
        let n = 1500;
        let g = Grid {
            columns: n,
            rows: n,
            cell: 1.0,
            bottom: -10.0,
            top: vec![0.0; (n * n) as usize],
            under: vec![],
            paint: vec![],
        };
        let p = g.pyramid();
        // grazing, a hair over the top the whole way across: it never meets it
        let d = Vec3::new(1.0, 0.3, 0.0).normalize();
        assert_eq!(march(&p, Vec3::new(-1.0, 1.0, 0.01), d), None);
        // and dipping into it at the far side
        let d = Vec3::new(1.0, 1.0, -0.004).normalize();
        let hit = march(&p, Vec3::new(0.5, 0.5, 2.0), d).expect("far off");
        assert_eq!(hit.face, Face::Top);
        assert!(hit.column > 300, "{}", hit.column);
    }
}
