//! The clean-up after the warm-up: an edge-keeping smoothing of what grain is left, our own
//! "à-trous" filter (a blur whose taps spread twice as far each pass, with holes between).
//!
//! It smooths the light falling on the material, not the material's own colour: each pixel's
//! colour is split into its albedo (the wood, its grain, the paint) and the light on it, the
//! light is smoothed, and the albedo put back, so grain lines and painted edges stay crisp.
//! A tap counts less the more its surface faces another way (normals), the further it is in
//! depth than the slope there explains (a wall's edge, the block's outline), and the more its
//! light differs beyond what the pixel's own measured noise explains (a shadow's edge).

/// What the filter reads: the picture and, for each pixel, the first surface its middle ray
/// met.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    /// Each pixel's mean light, linear, where it shows material.
    pub colour: Vec<[f32; 3]>,
    /// The surface's own colour there, linear.
    pub albedo: Vec<[f32; 3]>,
    /// Its normal, unit length.
    pub normal: Vec<[f32; 3]>,
    /// How far it is from the eye, mm; infinite where the pixel shows no material.
    pub depth: Vec<f32>,
    /// The variance of the pixel's mean brightness (as the warm-up measures it).
    pub variance: Vec<f32>,
}

/// Passes of the filter: taps 1, 2, 4, 8 and 16 pixels apart, together reaching about 60.
pub const PASSES: u32 = 5;
/// The darkest an albedo is taken to be when the light is split from it.
const LEAST_ALBEDO: f32 = 0.02;
/// How sharply a tap facing another way counts less (a power of the normals' cosine).
const NORMAL_POWER: i32 = 64;
/// How much depth difference, beyond the slope's, a tap is allowed (in the slope's steps).
const DEPTH_SPREAD: f32 = 1.0;
/// How much brightness difference a tap is allowed, in the pixel's own standard deviations.
const LIGHT_SPREAD: f32 = 4.0;
/// The B3 spline's weights, the filter's shape.
const KERNEL: [f32; 5] = [1.0 / 16.0, 1.0 / 4.0, 3.0 / 8.0, 1.0 / 4.0, 1.0 / 16.0];

fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Frame {
    /// The picture with its grain smoothed away and its edges kept: each pixel's colour,
    /// linear; background pixels as they were.
    pub fn cleaned(&self) -> Vec<[f32; 3]> {
        let n = self.width * self.height;
        let albedo: Vec<[f32; 3]> = self
            .albedo
            .iter()
            .map(|a| a.map(|v| v.max(LEAST_ALBEDO)))
            .collect();
        let mut light: Vec<[f32; 3]> = (0..n)
            .map(|i| {
                let (c, a) = (self.colour[i], albedo[i]);
                [c[0] / a[0], c[1] / a[1], c[2] / a[2]]
            })
            .collect();
        let slope = self.depth_slopes();
        let deviation: Vec<f32> = self.variance.iter().map(|v| v.max(0.0).sqrt()).collect();
        for pass in 0..PASSES {
            light = self.pass(&light, &slope, &deviation, 1 << pass);
        }
        (0..n)
            .map(|i| {
                if self.depth[i].is_finite() {
                    let (l, a) = (light[i], albedo[i]);
                    [l[0] * a[0], l[1] * a[1], l[2] * a[2]]
                } else {
                    self.colour[i]
                }
            })
            .collect()
    }

    /// How much the depth changes from each pixel to the next, the larger way: what a
    /// smooth surface's own slope explains.
    fn depth_slopes(&self) -> Vec<f32> {
        let (w, h) = (self.width, self.height);
        let mut slope = vec![0.0; w * h];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let z = self.depth[i];
                if !z.is_finite() {
                    continue;
                }
                let step = |j: usize| {
                    let q = self.depth[j];
                    if q.is_finite() { (q - z).abs() } else { 0.0 }
                };
                // the smaller of the two sides each way: an edge on one side is not a slope
                let along = |a: Option<usize>, b: Option<usize>| match (a.map(step), b.map(step)) {
                    (Some(a), Some(b)) => a.min(b),
                    (Some(a), None) | (None, Some(a)) => a,
                    (None, None) => 0.0,
                };
                let across = along((x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1));
                let up = along((y > 0).then(|| i - w), (y + 1 < h).then_some(i + w));
                slope[i] = across.max(up);
            }
        }
        slope
    }

    /// One pass of the filter, its taps `spread` pixels apart, rows shared out between the
    /// processor's threads.
    fn pass(
        &self,
        light: &[[f32; 3]],
        slope: &[f32],
        deviation: &[f32],
        spread: usize,
    ) -> Vec<[f32; 3]> {
        let (w, h) = (self.width, self.height);
        let mut out = vec![[0.0; 3]; w * h];
        let threads = std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .div_ceil(2)
            .clamp(1, h.max(1));
        let rows = h.div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            for (band, chunk) in out.chunks_mut(rows * w).enumerate() {
                scope.spawn(move || {
                    for (k, px) in chunk.iter_mut().enumerate() {
                        let i = band * rows * w + k;
                        *px = self.tap(light, slope, deviation, spread, i);
                    }
                });
            }
        });
        out
    }

    /// Pixel `i` after one pass: its neighbours `spread` apart, each weighed by the
    /// filter's shape and how alike its surface and light are.
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "pixel offsets are small"
    )]
    fn tap(
        &self,
        light: &[[f32; 3]],
        slope: &[f32],
        deviation: &[f32],
        spread: usize,
        i: usize,
    ) -> [f32; 3] {
        let (w, h) = (self.width as isize, self.height as isize);
        let z = self.depth[i];
        if !z.is_finite() {
            return light[i];
        }
        let (x, y) = ((i as isize) % w, (i as isize) / w);
        let (n, l) = (self.normal[i], luminance(light[i]));
        let allow_z = DEPTH_SPREAD * slope[i] * spread as f32 + z * 1.0e-4;
        let allow_l = LIGHT_SPREAD * deviation[i] * (1.0 + l) + 1.0e-4;
        let (mut sum, mut weights) = ([0.0f32; 3], 0.0f32);
        let s = spread as isize;
        for (dy, ky) in (-2..=2).zip(KERNEL) {
            let qy = y + dy * s;
            if qy < 0 || qy >= h {
                continue;
            }
            for (dx, kx) in (-2..=2).zip(KERNEL) {
                let qx = x + dx * s;
                if qx < 0 || qx >= w {
                    continue;
                }
                let j = (qy * w + qx) as usize;
                let zq = self.depth[j];
                if !zq.is_finite() {
                    continue;
                }
                let facing = dot(n, self.normal[j]).max(0.0).powi(NORMAL_POWER);
                let by_depth = (-(zq - z).abs() / allow_z).exp();
                let by_light = (-(luminance(light[j]) - l).abs() / allow_l).exp();
                let weight = kx * ky * facing * by_depth * by_light;
                for c in 0..3 {
                    sum[c] += light[j][c] * weight;
                }
                weights += weight;
            }
        }
        if weights <= 0.0 {
            return light[i];
        }
        sum.map(|v| v / weights)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Noise from a fixed seed, about -0.5..0.5.
    struct Noise(u64);

    impl Noise {
        #[expect(clippy::cast_precision_loss, reason = "noise")]
        fn next(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 40) as f32 / (1u64 << 24) as f32) - 0.5
        }
    }

    /// 32 x 16 pixels facing the eye, flat light 1 with grain of `noise`, the left half at
    /// `left` (depth, albedo), the right at `right`.
    fn halves(left: (f32, f32), right: (f32, f32), noise: f32) -> Frame {
        let (w, h) = (32, 16);
        let mut rng = Noise(7);
        let mut f = Frame {
            width: w,
            height: h,
            ..Frame::default()
        };
        for _y in 0..h {
            for x in 0..w {
                let (z, a) = if x < w / 2 { left } else { right };
                let light = 1.0 + noise * rng.next();
                f.colour.push([light * a; 3]);
                f.albedo.push([a; 3]);
                f.normal.push([0.0, 0.0, 1.0]);
                f.depth.push(z);
                f.variance.push(noise * noise / 12.0);
            }
        }
        f
    }

    fn column(c: &[[f32; 3]], w: usize, x: usize) -> Vec<f32> {
        c.iter().skip(x).step_by(w).map(|p| p[0]).collect()
    }

    fn mean(v: &[f32]) -> f32 {
        #[expect(clippy::cast_precision_loss, reason = "a small count")]
        let n = v.len() as f32;
        v.iter().sum::<f32>() / n
    }

    fn spread(v: &[f32]) -> f32 {
        let m = mean(v);
        #[expect(clippy::cast_precision_loss, reason = "a small count")]
        let n = v.len() as f32;
        (v.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / n).sqrt()
    }

    #[test]
    fn a_step_in_depth_stays_sharp_while_the_grain_goes() {
        // a pocket's wall seen from above: the near top bright, the floor dark
        let f = halves((100.0, 0.8), (130.0, 0.2), 0.4);
        let out = f.cleaned();
        let (near, far) = (column(&out, 32, 15), column(&out, 32, 16));
        assert!(
            (mean(&near) - 0.8).abs() < 0.04,
            "near side {}",
            mean(&near)
        );
        assert!((mean(&far) - 0.2).abs() < 0.02, "far side {}", mean(&far));
        let before = spread(&column(&f.colour, 32, 8));
        let after = spread(&column(&out, 32, 8));
        assert!(after < before / 3.0, "grain {before} -> {after}");
    }

    #[test]
    fn a_painted_edge_at_one_depth_stays_sharp_too() {
        // the same depth and facing, only the colour changes: the light is smoothed across
        // it, the colours are not
        let f = halves((100.0, 0.8), (100.0, 0.2), 0.4);
        let out = f.cleaned();
        assert!((mean(&column(&out, 32, 15)) - 0.8).abs() < 0.04);
        assert!((mean(&column(&out, 32, 16)) - 0.2).abs() < 0.02);
    }

    #[test]
    fn background_pixels_are_left_as_they_are() {
        let mut f = halves((100.0, 0.5), (f32::INFINITY, 0.5), 0.4);
        for i in 0..f.colour.len() {
            if i % 32 >= 16 {
                f.colour[i] = [0.0; 3];
            }
        }
        let out = f.cleaned();
        assert!(column(&out, 32, 20).iter().all(|&v| v == 0.0));
        // and the material beside it does not take its black in
        assert!((mean(&column(&out, 32, 15)) - 0.5).abs() < 0.04);
    }

    #[test]
    fn an_already_clean_picture_is_not_blurred() {
        // a shadow's edge on one flat face, no grain: the light differs beyond the noise
        let mut f = halves((100.0, 0.5), (100.0, 0.5), 0.0);
        for i in 0..f.colour.len() {
            if i % 32 >= 16 {
                f.colour[i] = [0.1; 3];
            }
        }
        let out = f.cleaned();
        assert!((mean(&column(&out, 32, 15)) - 0.5).abs() < 1e-3);
        assert!((mean(&column(&out, 32, 16)) - 0.1).abs() < 1e-3);
    }
}
