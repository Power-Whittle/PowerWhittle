//! A slab from a photo: its edge found on the photo (a guide to check, not the truth), sized by
//! a line drawn over something measured or by its typed overall size, and trimmed of bark. The
//! edge, in sheet millimeters, goes to the Cut List Optimizer as the stock's outline.

// the geometry reads best in its own letters: x, y on the sheet, u, v on the photo
#![allow(clippy::many_single_char_names)]

use serde::{Deserialize, Serialize};

/// How a slab line was made from its photo; kept with the cut list to change it later.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Slab {
    /// The slab's edge on the photo, pixels from its top left, before the bark is trimmed.
    pub edge: Vec<[f64; 2]>,
    /// How different from the background a color must be to count as slab, 1 to 100.
    pub tolerance: f64,
    /// The person has checked the edge and said to use it.
    pub accepted: bool,
    /// A line drawn on the photo over something measured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measure: Option<Measure>,
    /// The slab's overall length and width as typed, mm; 0 where not typed. Typed sizes win
    /// over the measure line.
    pub overall: [f64; 2],
    /// Taken off all round the edge for bark and checking, mm.
    pub bark: f64,
}

impl Default for Slab {
    fn default() -> Self {
        Self {
            edge: Vec::new(),
            tolerance: 15.0,
            accepted: false,
            measure: None,
            overall: [0.0, 0.0],
            bark: 12.7,
        }
    }
}

/// A line on the photo, pixels, and how long it really is, mm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Measure {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub mm: f64,
}

impl Measure {
    pub fn pixels(&self) -> f64 {
        (self.to[0] - self.from[0]).hypot(self.to[1] - self.from[1])
    }
}

/// The slab as stock: its size, its trimmed edge on the sheet, and where the sheet's corners
/// are on the photo (shares of its width and height, as [`super::SheetPhoto::corners`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Shaped {
    pub length: f64,
    pub width: f64,
    pub outline: Vec<[f64; 2]>,
    pub corners: [[f64; 2]; 4],
}

impl Slab {
    /// The edge's box on the photo: left, top, right, bottom, pixels.
    fn bounds(&self) -> Option<[f64; 4]> {
        if self.edge.len() < 3 {
            return None;
        }
        let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for &[u, v] in &self.edge {
            b = [b[0].min(u), b[1].min(v), b[2].max(u), b[3].max(v)];
        }
        (b[2] > b[0] && b[3] > b[1]).then_some(b)
    }

    /// Whether the slab lies up and down the photo: its length then runs down it.
    pub fn upright(&self) -> bool {
        self.bounds().is_some_and(|[l, t, r, b]| b - t > r - l)
    }

    /// Millimeters per pixel along the slab's length and across its width, once there is a
    /// size to go by.
    pub fn scale(&self) -> Option<(f64, f64)> {
        let [l, t, r, b] = self.bounds()?;
        let (long, short) = if self.upright() {
            (b - t, r - l)
        } else {
            (r - l, b - t)
        };
        let [length, width] = self.overall;
        let line = self
            .measure
            .filter(|m| m.mm > 0.0 && m.pixels() > 1.0)
            .map(|m| m.mm / m.pixels());
        let along = (length > 0.0).then(|| length / long);
        let across = (width > 0.0).then(|| width / short);
        match (along, across) {
            (Some(x), Some(y)) => Some((x, y)),
            (Some(s), None) | (None, Some(s)) => Some((s, s)),
            (None, None) => line.map(|s| (s, s)),
        }
    }

    /// A point on the photo on the sheet, and back: sheet X along the slab's length, Y up
    /// (counterclockwise, as the sheet is drawn).
    pub fn to_sheet(&self, [u, v]: [f64; 2]) -> Option<[f64; 2]> {
        let [l, t, _, b] = self.bounds()?;
        let (sx, sy) = self.scale()?;
        Some(if self.upright() {
            [(v - t) * sx, (u - l) * sy]
        } else {
            [(u - l) * sx, (b - v) * sy]
        })
    }

    pub fn to_photo(&self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        let [l, t, _, b] = self.bounds()?;
        let (sx, sy) = self.scale()?;
        Some(if self.upright() {
            [l + y / sy, t + x / sx]
        } else {
            [l + x / sx, b - y / sy]
        })
    }

    /// How long the measure line reads at the scale in use, mm: a check on typed sizes.
    pub fn measure_reads(&self) -> Option<f64> {
        let m = self.measure?;
        let (a, b) = (self.to_sheet(m.from)?, self.to_sheet(m.to)?);
        Some((b[0] - a[0]).hypot(b[1] - a[1]))
    }

    /// The slab as stock, from a photo `pixels` big: `None` until it has an edge and a size.
    pub fn shaped(&self, pixels: [u32; 2]) -> Option<Shaped> {
        let [l, t, r, b] = self.bounds()?;
        let edge: Vec<[f64; 2]> = self
            .edge
            .iter()
            .map(|&p| self.to_sheet(p))
            .collect::<Option<_>>()?;
        let far = self.to_sheet(if self.upright() { [r, b] } else { [r, t] })?;
        let (length, width) = (far[0], far[1]);
        let mut outline = inset(&edge, self.bark.max(0.0));
        for p in &mut outline {
            *p = [p[0].clamp(0.0, length), p[1].clamp(0.0, width)];
        }
        let (w, h) = (f64::from(pixels[0].max(1)), f64::from(pixels[1].max(1)));
        let corner = |x: f64, y: f64| {
            let [u, v] = self.to_photo([x, y]).unwrap_or([l, b]);
            [u / w, v / h]
        };
        let corners = [
            corner(0.0, 0.0),
            corner(length, 0.0),
            corner(length, width),
            corner(0.0, width),
        ];
        Some(Shaped {
            length,
            width,
            outline,
            corners,
        })
    }
}

/// Twice the signed area: above 0 when the points go counterclockwise (Y up).
fn twice_area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum()
}

/// `outline` moved inward by `by` all round: each edge slid in, the corners where they meet.
/// Empty when nothing is left.
pub fn inset(outline: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    let n = outline.len();
    if n < 3 {
        return Vec::new();
    }
    if by <= 0.0 {
        return outline.to_vec();
    }
    // inward is to the left going counterclockwise
    let turn = twice_area(outline).signum();
    let normal = |a: [f64; 2], b: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy).max(1e-12);
        [-dy / len * turn, dx / len * turn]
    };
    let out: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let (prev, here, next) = (outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]);
            let (n1, n2) = (normal(prev, here), normal(here, next));
            // the corner of the two slid edges is along the mean normal
            let (mx, my) = (n1[0] + n2[0], n1[1] + n2[1]);
            let len = mx.hypot(my);
            if len < 1e-9 {
                return [here[0] + n1[0] * by, here[1] + n1[1] * by];
            }
            let (ux, uy) = (mx / len, my / len);
            // a sharp point is cut back rather than run far out
            let reach = by / (ux * n1[0] + uy * n1[1]).max(1.0 / 3.0);
            [here[0] + ux * reach, here[1] + uy * reach]
        })
        .collect();
    // gone too far in, the edges come out turned round (or the ring inside out)
    let reversed = (0..n)
        .filter(|&i| {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let (c, d) = (out[i], out[(i + 1) % n]);
            (b[0] - a[0]) * (d[0] - c[0]) + (b[1] - a[1]) * (d[1] - c[1]) <= 0.0
        })
        .count();
    if reversed * 2 > n || twice_area(&out) * turn <= 0.0 {
        return Vec::new();
    }
    out
}

/// Pixel color distance to count as background at a tolerance of 100.
const FULL: f64 = 200.0;
/// The side the photo is worked at, pixels: plenty for an edge, quick to search.
const WORK: usize = 400;

/// The slab's edge on a photo `w` × `h` pixels of RGB `rgb`: the background is whatever joins
/// the photo's border and looks like it, within `tolerance` (1 to 100); the slab is the
/// biggest thing left. Points on the photo, pixels, a few dozen. Empty when nothing stands out.
pub fn find_edge(rgb: &[u8], w: usize, h: usize, tolerance: f64) -> Vec<[f64; 2]> {
    if w < 4 || h < 4 || rgb.len() < w * h * 3 {
        return Vec::new();
    }
    let step = w.max(h).div_ceil(WORK).max(1);
    let small = shrink(rgb, w, h, step);
    let (sw, sh) = (w.div_ceil(step), h.div_ceil(step));
    let background = background(&small, sw, sh, tolerance.clamp(1.0, 100.0) / 100.0 * FULL);
    // thin things left standing (mortar lines, shadows, grass) are opened away
    let background = open_up(&background, sw, sh, (sw.max(sh) / 100).max(2));
    let Some(slab) = biggest(&background, sw, sh) else {
        return Vec::new();
    };
    let traced = trace(&slab, sw, sh);
    #[allow(clippy::cast_precision_loss)]
    let diagonal = (sw as f64).hypot(sh as f64);
    let mut tight = diagonal * 0.004;
    let mut points = simplify(&traced, tight);
    while points.len() > 60 {
        tight *= 1.5;
        points = simplify(&traced, tight);
    }
    #[allow(clippy::cast_precision_loss)]
    let s = step as f64;
    #[allow(clippy::cast_precision_loss)]
    let (fw, fh) = (w as f64, h as f64);
    points
        .into_iter()
        .map(|[x, y]| [(x * s).min(fw), (y * s).min(fh)])
        .collect()
}

/// The photo `step` times smaller, each pixel the mean of the block it stands for.
fn shrink(rgb: &[u8], w: usize, h: usize, step: usize) -> Vec<[f64; 3]> {
    let (sw, sh) = (w.div_ceil(step), h.div_ceil(step));
    let mut out = vec![[0.0; 3]; sw * sh];
    let mut count = vec![0.0f64; sw * sh];
    for y in 0..h {
        for x in 0..w {
            let i = (y / step) * sw + x / step;
            let p = (y * w + x) * 3;
            for (c, &v) in out[i].iter_mut().zip(&rgb[p..p + 3]) {
                *c += f64::from(v);
            }
            count[i] += 1.0;
        }
    }
    for (c, n) in out.iter_mut().zip(count) {
        for v in c {
            *v /= n.max(1.0);
        }
    }
    out
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The border's few main colors (a floor and a wall, say), by a short k-means.
fn border_colours(px: &[[f64; 3]], w: usize, h: usize) -> Vec<[f64; 3]> {
    let border: Vec<[f64; 3]> = (0..w)
        .flat_map(|x| [px[x], px[(h - 1) * w + x]])
        .chain((0..h).flat_map(|y| [px[y * w], px[y * w + w - 1]]))
        .collect();
    let k = 6.min(border.len());
    let mut centres: Vec<[f64; 3]> = (0..k).map(|i| border[i * border.len() / k]).collect();
    for _ in 0..8 {
        let mut sum = vec![[0.0; 3]; k];
        let mut n = vec![0.0f64; k];
        for c in &border {
            let near = (0..k)
                .min_by(|&a, &b| distance(*c, centres[a]).total_cmp(&distance(*c, centres[b])))
                .unwrap_or(0);
            for (s, v) in sum[near].iter_mut().zip(c) {
                *s += v;
            }
            n[near] += 1.0;
        }
        for ((centre, s), n) in centres.iter_mut().zip(sum).zip(n) {
            if n > 0.0 {
                *centre = [s[0] / n, s[1] / n, s[2] / n];
            }
        }
    }
    centres
}

/// Which pixels are background: like one of the border's colors and joined to the border.
fn background(px: &[[f64; 3]], w: usize, h: usize, within: f64) -> Vec<bool> {
    let colours = border_colours(px, w, h);
    let like = |i: usize| colours.iter().any(|&c| distance(px[i], c) <= within);
    let mut seen = vec![false; w * h];
    let mut todo: Vec<usize> = (0..w)
        .flat_map(|x| [x, (h - 1) * w + x])
        .chain((0..h).flat_map(|y| [y * w, y * w + w - 1]))
        .filter(|&i| like(i))
        .collect();
    for &i in &todo {
        seen[i] = true;
    }
    while let Some(i) = todo.pop() {
        let (x, y) = (i % w, i / w);
        let next = [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ];
        for j in next.into_iter().flatten() {
            if !seen[j] && like(j) {
                seen[j] = true;
                todo.push(j);
            }
        }
    }
    seen
}

/// The background grown by `r` pixels and shrunk back where it can: whatever of the rest is
/// thinner than about `2 r` goes to the background.
fn open_up(background: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    // the rest shrunk (background grown), then grown back
    let grown = spread(background, w, h, r);
    let rest: Vec<bool> = grown.iter().map(|b| !b).collect();
    let back = spread(&rest, w, h, r);
    back.iter().map(|b| !b).collect()
}

/// `on` grown by `r` pixels each way (a square), along rows and then columns.
fn spread(on: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    let mut rows = vec![false; w * h];
    for y in 0..h {
        let line = &on[y * w..(y + 1) * w];
        let mut last: Option<usize> = None;
        let mut next = line.iter().position(|&v| v);
        for x in 0..w {
            if line[x] {
                last = Some(x);
            }
            if next.is_some_and(|n| n < x) {
                next = line[x..].iter().position(|&v| v).map(|n| n + x);
            }
            let near = last.is_some_and(|l| x - l <= r) || next.is_some_and(|n| n - x <= r);
            rows[y * w + x] = near;
        }
    }
    let mut out = vec![false; w * h];
    for x in 0..w {
        let mut last: Option<usize> = None;
        let mut next = (0..h).find(|&y| rows[y * w + x]);
        for y in 0..h {
            if rows[y * w + x] {
                last = Some(y);
            }
            if next.is_some_and(|n| n < y) {
                next = (y..h).find(|&yy| rows[yy * w + x]);
            }
            out[y * w + x] = last.is_some_and(|l| y - l <= r) || next.is_some_and(|n| n - y <= r);
        }
    }
    out
}

/// The biggest joined patch that is not background, if it is more than a speck.
fn biggest(background: &[bool], w: usize, h: usize) -> Option<Vec<bool>> {
    let mut label = vec![0usize; w * h];
    let (mut best, mut best_size, mut next) = (0, 0, 0);
    for start in 0..w * h {
        if background[start] || label[start] != 0 {
            continue;
        }
        next += 1;
        label[start] = next;
        let (mut todo, mut size) = (vec![start], 0);
        while let Some(i) = todo.pop() {
            size += 1;
            let (x, y) = (i % w, i / w);
            let around = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for j in around.into_iter().flatten() {
                if !background[j] && label[j] == 0 {
                    label[j] = next;
                    todo.push(j);
                }
            }
        }
        if size > best_size {
            (best, best_size) = (next, size);
        }
    }
    (best_size * 200 >= w * h).then(|| label.iter().map(|&l| l == best).collect())
}

/// The eight around a pixel, clockwise (Y down) from the left.
const AROUND: [(i64, i64); 8] = [
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
];

/// The patch's edge, going round it pixel by pixel (Moore neighbors): pixel middles.
fn trace(inside: &[bool], w: usize, h: usize) -> Vec<[f64; 2]> {
    let at = |x: i64, y: i64| match (usize::try_from(x), usize::try_from(y)) {
        (Ok(x), Ok(y)) => x < w && y < h && inside[y * w + x],
        _ => false,
    };
    let Some(first) = inside.iter().position(|&v| v) else {
        return Vec::new();
    };
    let (Ok(sx), Ok(sy)) = (i64::try_from(first % w), i64::try_from(first / w)) else {
        return Vec::new();
    };
    let start = (sx, sy);
    let mut out = Vec::new();
    let (mut here, mut from) = (start, 0usize);
    for _ in 0..w * h * 4 {
        #[allow(clippy::cast_precision_loss)]
        out.push([here.0 as f64 + 0.5, here.1 as f64 + 0.5]);
        let mut moved = false;
        for k in 0..8 {
            let d = (from + k) % 8;
            let (dx, dy) = AROUND[d];
            if at(here.0 + dx, here.1 + dy) {
                here = (here.0 + dx, here.1 + dy);
                // look again from just past the pixel we came round
                from = (d + 6) % 8;
                moved = true;
                break;
            }
        }
        if !moved || here == start {
            break;
        }
    }
    out
}

/// Fewer points along much the same edge: none of the dropped ones more than `tight` off.
fn simplify(ring: &[[f64; 2]], tight: f64) -> Vec<[f64; 2]> {
    if ring.len() < 4 {
        return ring.to_vec();
    }
    // split the ring at its first point and the point farthest from it
    let far = (1..ring.len())
        .max_by(|&a, &b| {
            let d = |i: usize| (ring[i][0] - ring[0][0]).hypot(ring[i][1] - ring[0][1]);
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(1);
    let mut keep = vec![false; ring.len()];
    keep[0] = true;
    keep[far] = true;
    let closed: Vec<[f64; 2]> = ring.iter().copied().chain([ring[0]]).collect();
    peucker(&closed, 0, far, tight, &mut keep);
    peucker(&closed, far, ring.len(), tight, &mut keep);
    ring.iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

fn peucker(p: &[[f64; 2]], a: usize, b: usize, tight: f64, keep: &mut [bool]) {
    if b <= a + 1 {
        return;
    }
    let (s, e) = (p[a], p[b]);
    let (dx, dy) = (e[0] - s[0], e[1] - s[1]);
    let len = dx.hypot(dy);
    let off = |q: [f64; 2]| {
        if len < 1e-12 {
            (q[0] - s[0]).hypot(q[1] - s[1])
        } else {
            ((q[0] - s[0]) * dy - (q[1] - s[1]) * dx).abs() / len
        }
    };
    let (mut worst, mut at) = (0.0, a);
    for (i, &q) in p.iter().enumerate().take(b).skip(a + 1) {
        let d = off(q);
        if d > worst {
            (worst, at) = (d, i);
        }
    }
    if worst > tight {
        if at < keep.len() {
            keep[at] = true;
        }
        peucker(p, a, at, tight, keep);
        peucker(p, at, b, tight, keep);
    }
}

#[cfg(test)]
#[path = "slab_tests.rs"]
mod tests;
