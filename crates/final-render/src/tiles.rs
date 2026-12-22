//! A picture made a tile at a time: each tile warms up on the card on its own, comes back
//! as its sums, and is put in its place; once all are in, the clean-up and the background
//! make the picture. Tiles keep what the card holds at once small, whatever the picture's
//! size.

use crate::clean_up::Frame;
use crate::look::Background;
use crate::picture::{Picture, compose};

/// The widest and tallest a tile is, pixels: 256 thousand pixels, a few megabytes of sums.
pub const TILE: u32 = 512;

/// A tile: its left, top, width and height in the picture, pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

/// The tiles of a `width` x `height` picture, row by row, none over [`TILE`] either way.
pub fn tiles(width: u32, height: u32) -> Vec<Tile> {
    let mut out = vec![];
    let mut top = 0;
    while top < height {
        let mut left = 0;
        while left < width {
            out.push(Tile {
                left,
                top,
                width: TILE.min(width - left),
                height: TILE.min(height - top),
            });
            left += TILE;
        }
        top += TILE;
    }
    out
}

/// What the card gives back for a tile after `samples` samples a pixel: per pixel, the
/// light summed with how many samples met material, its brightness moments, and what its
/// middle ray met (normal and depth, then albedo and whether it met anything).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sums {
    pub samples: u32,
    pub light: Vec<[f32; 4]>,
    pub moments: Vec<[f32; 2]>,
    pub surface: Vec<[f32; 8]>,
}

/// The picture being put together.
#[derive(Clone, Debug, PartialEq)]
pub struct Assembly {
    frame: Frame,
    coverage: Vec<f32>,
}

impl Assembly {
    pub fn new(width: u32, height: u32) -> Self {
        let (w, h) = (width as usize, height as usize);
        let n = w * h;
        Self {
            frame: Frame {
                width: w,
                height: h,
                colour: vec![[0.0; 3]; n],
                albedo: vec![[0.0; 3]; n],
                normal: vec![[0.0, 0.0, 1.0]; n],
                depth: vec![f32::INFINITY; n],
                variance: vec![0.0; n],
            },
            coverage: vec![0.0; n],
        }
    }

    /// `sums` of `tile` put in their place.
    #[expect(clippy::cast_precision_loss, reason = "sample counts")]
    pub fn put(&mut self, tile: Tile, sums: &Sums) {
        let n = sums.samples.max(1) as f32;
        let w = self.frame.width;
        for y in 0..tile.height as usize {
            for x in 0..tile.width as usize {
                let k = y * tile.width as usize + x;
                let i = (tile.top as usize + y) * w + tile.left as usize + x;
                let [r, g, b, met] = sums.light[k];
                let coverage = met / n;
                // the light of the material the pixel shows, not darkened by its edge
                let of_material = if met > 0.0 { met } else { 1.0 };
                self.frame.colour[i] = [r / of_material, g / of_material, b / of_material];
                self.coverage[i] = coverage;
                let s = sums.surface[k];
                if s[7] > 0.0 {
                    self.frame.normal[i] = [s[0], s[1], s[2]];
                    self.frame.depth[i] = s[3];
                    self.frame.albedo[i] = [s[4], s[5], s[6]];
                } else {
                    self.frame.depth[i] = f32::INFINITY;
                }
                let [m1, m2] = sums.moments[k];
                let mean = m1 / n;
                self.frame.variance[i] = (m2 / n - mean * mean).max(0.0) / (n - 1.0).max(1.0);
            }
        }
    }

    /// The finished picture: cleaned, toned and laid over `background`.
    pub fn finish(&self, background: Background, exposure: f32) -> Picture {
        let cleaned = self.frame.cleaned();
        compose(
            u32::try_from(self.frame.width).expect("a picture's width"),
            u32::try_from(self.frame.height).expect("a picture's height"),
            &cleaned,
            &self.coverage,
            background,
            exposure,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_cover_the_picture_once_and_none_is_too_big() {
        let t = tiles(1200, 600);
        assert_eq!(t.len(), 6);
        let area: u32 = t.iter().map(|t| t.width * t.height).sum();
        assert_eq!(area, 1200 * 600);
        assert!(t.iter().all(|t| t.width <= TILE && t.height <= TILE));
        assert_eq!(
            t[5],
            Tile {
                left: 1024,
                top: 512,
                width: 176,
                height: 88
            }
        );
        assert_eq!(tiles(16, 16).len(), 1);
    }

    #[test]
    fn a_tile_s_sums_land_in_its_place_as_means_and_coverage() {
        let mut a = Assembly::new(4, 2);
        let tile = Tile {
            left: 2,
            top: 1,
            width: 2,
            height: 1,
        };
        let sums = Sums {
            samples: 4,
            // all four samples met material; then only two did
            light: vec![[2.0, 2.0, 2.0, 4.0], [1.0, 1.0, 1.0, 2.0]],
            moments: vec![[2.0, 1.0], [0.0, 0.0]],
            surface: vec![[0.0, 0.0, 1.0, 50.0, 0.5, 0.5, 0.5, 1.0], [0.0; 8]],
        };
        a.put(tile, &sums);
        assert_eq!(a.frame.colour[6], [0.5; 3]);
        assert_eq!(a.coverage[6], 1.0);
        // half covered, but the material's own light, not half of it
        assert_eq!((a.frame.colour[7], a.coverage[7]), ([0.5; 3], 0.5));
        assert_eq!(a.frame.depth[6], 50.0);
        assert!(a.frame.depth[7].is_infinite());
        // samples of 0.5 each: no spread at all
        assert_eq!(a.frame.variance[6], 0.0);
    }

    #[test]
    fn a_finished_transparent_picture_is_see_through_where_nothing_was_met() {
        let mut a = Assembly::new(2, 1);
        let sums = Sums {
            samples: 1,
            light: vec![[0.3, 0.3, 0.3, 1.0], [0.0; 4]],
            moments: vec![[0.2, 0.04], [0.0, 0.0]],
            surface: vec![[0.0, 0.0, 1.0, 10.0, 0.5, 0.5, 0.5, 1.0], [0.0; 8]],
        };
        a.put(
            Tile {
                left: 0,
                top: 0,
                width: 2,
                height: 1,
            },
            &sums,
        );
        let p = a.finish(Background::Transparent, 1.0);
        assert_eq!((p.rgba[3], p.rgba[7]), (255, 0));
        assert!(p.rgba[0] > 0);
    }
}
